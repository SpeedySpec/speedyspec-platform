//! The checks every storage and keyring adapter passes, so the options, Vault and memory adapters answer alike.

use std::rc::Rc;

use crate::{
    DataKey, Keyring, Scope, SealedRecord, SealedSecret, SecretName, SecretStorage, SecretsError,
    WrappedKey,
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

fn sealed(tag: u8) -> SealedSecret {
    SealedSecret {
        format: 1,
        wrapped: WrappedKey {
            keyring: "conformance".to_owned(),
            key_id: "0011223344556677".to_owned(),
            bytes: vec![tag; 40],
        },
        nonce: vec![tag; 24],
        ciphertext: vec![tag.wrapping_add(1); 33],
        created_at: 1_764_460_800 + i64::from(tag),
        fingerprint: format!("{tag:016x}"),
    }
}

fn record(tag: u8, previous: Option<u8>) -> SealedRecord {
    SealedRecord {
        current: sealed(tag),
        previous: previous.map(sealed),
    }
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

    // delete_twice
    let store = make();
    store.store(&SITE, &key, &first).expect("store");
    let a = store.delete(&SITE, &key).expect("delete");
    let b = store.delete(&SITE, &key).expect("delete");
    let after = store.load(&SITE, &key).expect("load");
    check("delete_twice", a && !b && after.is_none(), &|| {
        format!("{a} {b} {after:?}")
    });

    // scopes_isolated
    let store = make();
    store.store(&SITE, &key, &record(1, None)).expect("store");
    store
        .store(&OTHER_SITE, &key, &record(2, None))
        .expect("store");
    store
        .store(&NETWORK, &key, &record(3, None))
        .expect("store");
    let tags: Vec<_> = [SITE, OTHER_SITE, NETWORK]
        .iter()
        .map(|s| {
            store
                .load(s, &key)
                .expect("load")
                .map(|r| r.current.created_at)
        })
        .collect();
    let want: Vec<_> = (1..=3u8)
        .map(|t| Some(sealed(t).created_at))
        .collect::<Vec<_>>();
    check("scopes_isolated", tags == want, &|| format!("{tags:?}"));
    store.delete(&OTHER_SITE, &key).expect("delete");
    let kept = store.load(&SITE, &key).expect("load").is_some()
        && store.load(&NETWORK, &key).expect("load").is_some();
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
    let mut listed = store.names(&SITE).expect("names");
    listed.sort();
    let want = vec![name("a-first"), name("b.second"), name("c_third")];
    check("names_lists", listed == want, &|| format!("{listed:?}"));
    let other = store.names(&OTHER_SITE).expect("names");
    check("names_lists_scope", other.is_empty(), &|| {
        format!("{other:?}")
    });
}

/// Runs every keyring check. `make` gives a keyring holding the same master key each time. Panics naming the
/// failing check.
pub fn keyring_suite(make: impl Fn() -> Rc<dyn Keyring>) {
    let check = |c: &str, ok: bool, detail: &dyn Fn() -> String| ensure("keyring", c, ok, detail);
    let keyring = make();
    let key = DataKey::from_bytes(core::array::from_fn(|i| {
        u8::try_from(i).unwrap_or(0) ^ 0x5a
    }));

    // wrap_round_trip
    let wrapped = keyring.wrap(&SITE, &key).expect("wrap");
    check(
        "wrap_names_keyring",
        wrapped.keyring == keyring.id(),
        &|| format!("{} vs {}", wrapped.keyring, keyring.id()),
    );
    check(
        "wrap_hides_key",
        !wrapped
            .bytes
            .windows(key.as_bytes().len())
            .any(|w| w == key.as_bytes()),
        &|| "the wrapped bytes contain the data key".to_owned(),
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

    // other_scope_refused
    for other in [OTHER_SITE, NETWORK] {
        let got = keyring.unwrap(&other, &wrapped);
        check(
            "other_scope_refused",
            matches!(got, Err(SecretsError::Tampered | SecretsError::KeyMismatch)),
            &|| format!("{}: {:?}", other.aad_label(), got.as_ref().map(|_| "a key")),
        );
    }

    // tampered_refused
    let mut tampered = wrapped.clone();
    if let Some(last) = tampered.bytes.last_mut() {
        *last ^= 0x01;
    }
    let got = keyring.unwrap(&SITE, &tampered);
    check(
        "tampered_refused",
        matches!(got, Err(SecretsError::Tampered | SecretsError::KeyMismatch)),
        &|| format!("{:?}", got.as_ref().map(|_| "a key")),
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
