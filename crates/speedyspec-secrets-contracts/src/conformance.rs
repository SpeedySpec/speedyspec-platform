//! The checks every storage, keyring and secrets-store adapter passes, so the options, Vault and memory adapters
//! answer alike.

use std::cell::Cell;
use std::rc::Rc;

use zeroize::Zeroizing;

use crate::{
    DATA_KEY_LEN, DataKey, Keyring, Scope, SealedRecord, SealedSecret, Secret, SecretName,
    SecretStorage, SecretsError, SecretsStore, WrappedKey,
};

fn ensure(kind: &str, check: &str, ok: bool, detail: impl FnOnce() -> String) {
    assert!(ok, "{kind} check `{check}` failed: {}", detail());
}

fn name(n: &str) -> SecretName {
    SecretName::new(n).expect("a valid name")
}

const SITE: Scope = Scope::Site {
    network: 1,
    blog: 1,
};
const OTHER_SITE: Scope = Scope::Site {
    network: 1,
    blog: 2,
};
const NETWORK: Scope = Scope::Network { network: 1 };
const OTHER_NETWORK: Scope = Scope::Network { network: 2 };
const OTHER_NETWORK_SITE: Scope = Scope::Site {
    network: 2,
    blog: 1,
};
const SCOPES: [Scope; 5] = [SITE, OTHER_SITE, NETWORK, OTHER_NETWORK, OTHER_NETWORK_SITE];

fn sealed(tag: u8) -> SealedSecret {
    SealedSecret::new(
        1,
        WrappedKey::new("conformance", "0011223344556677", vec![tag; 40]),
        vec![tag; 24],
        vec![tag.wrapping_add(1); 33],
        1_764_460_800 + i64::from(tag),
        format!("{tag:016x}"),
    )
}

fn record(tag: u8, previous: Option<u8>) -> SealedRecord {
    SealedRecord::new(sealed(tag), previous.map(sealed))
}

fn is_conflict(r: &Result<(), SecretsError>) -> bool {
    matches!(r, Err(SecretsError::Conflict))
}

/// Runs every storage check. `make` gives a fresh, empty store each time. Panics naming the failing check.
pub fn storage_suite(make: impl Fn() -> Rc<dyn SecretStorage>) {
    let check = |c: &str, ok: bool, detail: &dyn Fn() -> String| ensure("storage", c, ok, detail);

    // missing_name_is_none
    let store = make();
    let got = store.load(&SITE, &name("missing")).expect("load");
    check("missing_name_is_none", got.is_none(), &|| {
        format!("{got:?}")
    });

    // round_trip, with and without PREVIOUS, and a store replaces
    let store = make();
    let key = name("api_key");
    let first = record(1, None);
    store.store(&SITE, &key, &first).expect("store");
    let got = store.load(&SITE, &key).expect("load");
    check("round_trip", got.as_ref() == Some(&first), &|| {
        format!("{got:?}")
    });
    let second = record(2, Some(1));
    store.store(&SITE, &key, &second).expect("store");
    let got = store.load(&SITE, &key).expect("load");
    check(
        "round_trip_previous",
        got.as_ref() == Some(&second),
        &|| format!("{got:?}"),
    );

    // store_if_creates, then a create that races an existing record conflicts and writes nothing
    let store = make();
    let created = store.store_if(&SITE, &key, None, &first);
    check("store_if_creates", created.is_ok(), &|| {
        format!("{created:?}")
    });
    let raced = store.store_if(&SITE, &key, None, &second);
    let kept = store.load(&SITE, &key).expect("load");
    check(
        "store_if_create_races",
        is_conflict(&raced) && kept.as_ref() == Some(&first),
        &|| format!("{raced:?} {kept:?}"),
    );

    // store_if_swaps when the expected record is stored
    let swapped = store.store_if(&SITE, &key, Some(&first), &second);
    let got = store.load(&SITE, &key).expect("load");
    check(
        "store_if_swaps",
        swapped.is_ok() && got.as_ref() == Some(&second),
        &|| format!("{swapped:?} {got:?}"),
    );

    // store_if_stale: the expected record was replaced, or never stored
    let stale = store.store_if(&SITE, &key, Some(&first), &record(3, Some(2)));
    let got = store.load(&SITE, &key).expect("load");
    check(
        "store_if_stale",
        is_conflict(&stale) && got.as_ref() == Some(&second),
        &|| format!("{stale:?} {got:?}"),
    );
    let missing = store.store_if(&SITE, &name("never_set"), Some(&first), &second);
    let got = store.load(&SITE, &name("never_set")).expect("load");
    check(
        "store_if_stale_missing",
        is_conflict(&missing) && got.is_none(),
        &|| format!("{missing:?} {got:?}"),
    );

    // delete_twice
    let store = make();
    store.store(&SITE, &key, &first).expect("store");
    let a = store.delete(&SITE, &key).expect("delete");
    let b = store.delete(&SITE, &key).expect("delete");
    let after = store.load(&SITE, &key).expect("load");
    check("delete_twice", a && !b && after.is_none(), &|| {
        format!("{a} {b} {after:?}")
    });

    // scopes_isolated, across two networks
    let store = make();
    for (tag, scope) in (1u8..).zip(SCOPES.iter()) {
        store.store(scope, &key, &record(tag, None)).expect("store");
    }
    let times: Vec<_> = SCOPES
        .iter()
        .map(|s| {
            store
                .load(s, &key)
                .expect("load")
                .map(|r| r.current().created_at())
        })
        .collect();
    let want: Vec<_> = (1u8..=5).map(|t| Some(sealed(t).created_at())).collect();
    check("scopes_isolated", times == want, &|| format!("{times:?}"));
    store.delete(&OTHER_SITE, &key).expect("delete");
    store.delete(&OTHER_NETWORK, &key).expect("delete");
    let kept = [SITE, NETWORK, OTHER_NETWORK_SITE]
        .iter()
        .all(|s| store.load(s, &key).expect("load").is_some());
    check("scopes_isolated_delete", kept, &|| {
        "deleting in one scope removed another".to_owned()
    });

    // names_lists
    let store = make();
    for n in ["b.second", "a-first", "c_third"] {
        store
            .store(&SITE, &name(n), &record(1, None))
            .expect("store");
    }
    store
        .store(&NETWORK, &name("network_only"), &record(1, None))
        .expect("store");
    store
        .store(&OTHER_NETWORK_SITE, &name("elsewhere"), &record(1, None))
        .expect("store");
    let mut listed = store.names(&SITE).expect("names");
    listed.sort();
    let want = vec![name("a-first"), name("b.second"), name("c_third")];
    check("names_lists", listed == want, &|| format!("{listed:?}"));
    let other = store.names(&OTHER_SITE).expect("names");
    check("names_lists_scope", other.is_empty(), &|| {
        format!("{other:?}")
    });
}

fn hex(bytes: &[u8], upper: bool) -> String {
    bytes
        .iter()
        .map(|b| {
            if upper {
                format!("{b:02X}")
            } else {
                format!("{b:02x}")
            }
        })
        .collect()
}

/// Base64 without padding, in the standard or URL-safe alphabet.
fn base64(bytes: &[u8], url_safe: bool) -> String {
    let alphabet: &[u8; 64] = if url_safe {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"
    } else {
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
    };
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..=chunk.len() {
            out.push(char::from(alphabet[((n >> (18 - 6 * i)) & 63) as usize]));
        }
    }
    out
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn refused(got: &Result<impl Sized, SecretsError>) -> String {
    match got {
        Ok(_) => "accepted".to_owned(),
        Err(e) => format!("{e:?}"),
    }
}

/// Runs every keyring check. `make` gives a keyring holding the same master key each time. Panics naming the
/// failing check.
pub fn keyring_suite(make: impl Fn() -> Rc<dyn Keyring>) {
    let check = |c: &str, ok: bool, detail: &dyn Fn() -> String| ensure("keyring", c, ok, detail);
    let keyring = make();
    let mut bytes = Zeroizing::new([0u8; DATA_KEY_LEN]);
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::try_from(i).unwrap_or(0) ^ 0x5a;
    }
    let key = DataKey::from_bytes(bytes);

    // wrap_round_trip
    let wrapped = keyring.wrap(&SITE, &key).expect("wrap");
    check(
        "wrap_names_keyring",
        wrapped.keyring() == keyring.id(),
        &|| format!("{} vs {}", wrapped.keyring(), keyring.id()),
    );

    // wrap_hides_key: not raw, hex or base64
    let raw = key.as_bytes();
    let copies = [
        raw.to_vec(),
        hex(raw, false).into_bytes(),
        hex(raw, true).into_bytes(),
        base64(raw, false).into_bytes(),
        base64(raw, true).into_bytes(),
    ];
    let leaked = copies.iter().any(|c| contains(wrapped.bytes(), c));
    check("wrap_hides_key", !leaked, &|| {
        "the wrapped bytes contain the data key".to_owned()
    });
    let twice = keyring.wrap(&SITE, &key).expect("wrap");
    check(
        "wrap_is_randomized",
        twice.bytes() != wrapped.bytes(),
        &|| "two wraps of the same key are identical".to_owned(),
    );

    let back = keyring.unwrap(&SITE, &wrapped).expect("unwrap");
    check(
        "wrap_round_trip",
        back.as_bytes() == key.as_bytes(),
        &|| "unwrap gave another key".to_owned(),
    );

    // a fresh keyring with the same master key unwraps it too
    let again = make().unwrap(&SITE, &wrapped).expect("unwrap");
    check(
        "wrap_survives_restart",
        again.as_bytes() == key.as_bytes(),
        &|| "another instance gave another key".to_owned(),
    );

    // rewrap_round_trip
    let rewrapped = keyring.rewrap(&SITE, &wrapped).expect("rewrap");
    let back = keyring.unwrap(&SITE, &rewrapped).expect("unwrap");
    check(
        "rewrap_round_trip",
        back.as_bytes() == key.as_bytes(),
        &|| "unwrapping the rewrapped key gave another key".to_owned(),
    );

    // other_scope_refused, by unwrap and rewrap
    for other in [OTHER_SITE, NETWORK, OTHER_NETWORK, OTHER_NETWORK_SITE] {
        let got = keyring.unwrap(&other, &wrapped);
        check(
            "other_scope_refused",
            matches!(got, Err(SecretsError::Tampered)),
            &|| format!("{}: {}", other.aad_label(), refused(&got)),
        );
        let got = keyring.rewrap(&other, &wrapped);
        check(
            "rewrap_other_scope_refused",
            matches!(got, Err(SecretsError::Tampered)),
            &|| format!("{}: {}", other.aad_label(), refused(&got)),
        );
    }

    // tampered_refused, by unwrap and rewrap, at the first and last byte
    for at in [0, wrapped.bytes().len().saturating_sub(1)] {
        let mut changed = wrapped.bytes().to_vec();
        if let Some(b) = changed.get_mut(at) {
            *b ^= 0x01;
        }
        let tampered = WrappedKey::new(wrapped.keyring(), wrapped.key_id(), changed);
        let got = keyring.unwrap(&SITE, &tampered);
        check(
            "tampered_refused",
            matches!(got, Err(SecretsError::Tampered)),
            &|| format!("byte {at}: {}", refused(&got)),
        );
        let got = keyring.rewrap(&SITE, &tampered);
        check(
            "rewrap_tampered_refused",
            matches!(got, Err(SecretsError::Tampered)),
            &|| format!("byte {at}: {}", refused(&got)),
        );
    }

    // unknown_key_id_refused
    let unknown = WrappedKey::new(
        wrapped.keyring(),
        format!("{}-retired", wrapped.key_id()),
        wrapped.bytes().to_vec(),
    );
    let got = keyring.unwrap(&SITE, &unknown);
    check(
        "unknown_key_id_refused",
        matches!(got, Err(SecretsError::KeyMismatch)),
        &|| refused(&got),
    );
    let got = keyring.rewrap(&SITE, &unknown);
    check(
        "rewrap_unknown_key_id_refused",
        matches!(got, Err(SecretsError::KeyMismatch)),
        &|| refused(&got),
    );

    // other_keyring_refused
    let foreign = WrappedKey::new(
        format!("{}-other", keyring.id()),
        wrapped.key_id(),
        wrapped.bytes().to_vec(),
    );
    let got = keyring.unwrap(&SITE, &foreign);
    check(
        "other_keyring_refused",
        matches!(got, Err(SecretsError::KeyMismatch)),
        &|| refused(&got),
    );
    let got = keyring.rewrap(&SITE, &foreign);
    check(
        "rewrap_other_keyring_refused",
        matches!(got, Err(SecretsError::KeyMismatch)),
        &|| refused(&got),
    );

    // fingerprint_shape
    let fp = keyring.fingerprint(&SITE, b"value").expect("fingerprint");
    let same = keyring.fingerprint(&SITE, b"value").expect("fingerprint");
    let other = keyring.fingerprint(&SITE, b"other").expect("fingerprint");
    check(
        "fingerprint_shape",
        fp.len() == 16 && fp.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')),
        &|| fp.clone(),
    );
    check("fingerprint_stable", fp == same && fp != other, &|| {
        format!("{fp} {same} {other}")
    });
}

/// A generator answering `value`, counting its calls.
fn generator<'a>(
    value: &'a [u8],
    calls: &'a Cell<u32>,
) -> impl Fn() -> Result<Zeroizing<Vec<u8>>, SecretsError> + 'a {
    move || {
        calls.set(calls.get() + 1);
        Ok(Zeroizing::new(value.to_vec()))
    }
}

/// Runs every secrets-store check. `make` gives a fresh, empty store each time. Panics naming the failing check.
pub fn secrets_store_suite(make: impl Fn() -> Rc<dyn SecretsStore>) {
    let check =
        |c: &str, ok: bool, detail: &dyn Fn() -> String| ensure("secrets store", c, ok, detail);
    let key = name("generated_key");

    // get_absent_is_none
    let store = make();
    let got = store.get(&SITE, &key).expect("get");
    check("get_absent_is_none", got.is_none(), &|| format!("{got:?}"));

    // create_then_get_same
    let calls = Cell::new(0);
    let made = store
        .get_or_create(&SITE, &key, &generator(b"first-value", &calls))
        .expect("get_or_create");
    let read = store.get(&SITE, &key).expect("get");
    check(
        "create_then_get_same",
        made.reveal() == b"first-value"
            && read.as_ref().map(Secret::reveal) == Some(&b"first-value"[..])
            && read.as_ref().map(Secret::fingerprint) == Some(made.fingerprint()),
        &|| format!("{made:?} {read:?}"),
    );

    // second_create_keeps_first: the second generator is never called
    let second_calls = Cell::new(0);
    let again = store
        .get_or_create(&SITE, &key, &generator(b"second-value", &second_calls))
        .expect("get_or_create");
    check(
        "second_create_keeps_first",
        again.reveal() == b"first-value" && second_calls.get() == 0 && calls.get() == 1,
        &|| format!("{again:?} generator calls {}", second_calls.get()),
    );

    // generator_error_stores_nothing
    let store = make();
    let refused = store.get_or_create(&SITE, &key, &|| {
        Err(SecretsError::Unavailable("no entropy".to_owned()))
    });
    let after = store.get(&SITE, &key).expect("get");
    check(
        "generator_error_stores_nothing",
        matches!(refused, Err(SecretsError::Unavailable(_))) && after.is_none(),
        &|| format!("{} {after:?}", refused_label(&refused)),
    );

    // names_are_scoped: a site and a network secret of one name are apart
    let store = make();
    let calls = Cell::new(0);
    let site = store
        .get_or_create(&SITE, &key, &generator(b"site-value", &calls))
        .expect("get_or_create");
    let network = store
        .get_or_create(&NETWORK, &key, &generator(b"network-value", &calls))
        .expect("get_or_create");
    let site_read = store.get(&SITE, &key).expect("get");
    let network_read = store.get(&NETWORK, &key).expect("get");
    let other_site = store.get(&OTHER_SITE, &key).expect("get");
    check(
        "names_are_scoped",
        site.reveal() == b"site-value"
            && network.reveal() == b"network-value"
            && site_read.as_ref().map(Secret::reveal) == Some(&b"site-value"[..])
            && network_read.as_ref().map(Secret::reveal) == Some(&b"network-value"[..])
            && other_site.is_none()
            && calls.get() == 2,
        &|| format!("{site:?} {network:?} {other_site:?}"),
    );
}

fn refused_label(got: &Result<Secret, SecretsError>) -> String {
    match got {
        Ok(s) => format!("accepted {s:?}"),
        Err(e) => format!("{e:?}"),
    }
}
