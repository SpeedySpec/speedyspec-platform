use proptest::prelude::*;
use speedyspec_secrets_contracts::{
    Cipher, DataKey, KeyDerivation, Keyring, Scope, SealedRecord, SealedSecret, Secret, SecretName,
    SecretStorage, SecretVersion, SecretsError, WrappedKey, Zeroizing,
};
use speedyspec_wp_hooks_contracts::HookError;

const VALUE: &str = "Sk-Live Hunter2!";

fn sealed(tag: u8) -> SealedSecret {
    SealedSecret::new(
        1,
        WrappedKey::new("local", "0011223344556677", vec![tag; 72]),
        vec![tag.wrapping_add(1); 24],
        vec![tag.wrapping_add(2); 41],
        1_764_460_800 + i64::from(tag),
        "0123456789abcdef",
    )
}

#[test]
fn name_rejects_uppercase_and_long() {
    assert!(SecretName::new("A").is_err());
    assert!(SecretName::new("").is_err());
    assert!(SecretName::new("has space").is_err());
    assert!(SecretName::new("a/b").is_err());
    assert!(SecretName::new(&"a".repeat(151)).is_err());

    let longest = "a".repeat(150);
    assert_eq!(SecretName::new(&longest).unwrap().as_str(), longest);
    let name = SecretName::new("akismet.api_key-2").unwrap();
    assert_eq!(name.as_str(), "akismet.api_key-2");
    assert!(matches!(
        SecretName::new("A"),
        Err(SecretsError::Invalid(_))
    ));
}

#[test]
fn scope_aad_labels() {
    assert_eq!(
        Scope::Site {
            network: 1,
            blog: 7
        }
        .aad_label(),
        "site:1:7"
    );
    assert_eq!(Scope::Network { network: 3 }.aad_label(), "network:3");
    assert_ne!(SecretVersion::Current, SecretVersion::Previous);
}

#[test]
fn secret_debug_hides_value() {
    let s = Secret::new(
        Zeroizing::new(VALUE.as_bytes().to_vec()),
        "0123456789abcdef".to_owned(),
    );
    assert_eq!(s.reveal(), VALUE.as_bytes());
    assert_eq!(s.fingerprint(), "0123456789abcdef");
    let debug = format!("{s:?}");
    assert!(!debug.contains(VALUE), "{debug}");
    assert_eq!(debug, "Secret(fp=0123456789abcdef)");
    assert!(!format!("{s:#?}").contains(VALUE));
}

#[test]
fn data_key_debug_hides_bytes() {
    let key = DataKey::from_bytes(Zeroizing::new([0xAB; 32]));
    assert_eq!(key.as_bytes(), &[0xAB; 32]);
    let debug = format!("{key:?}");
    assert!(!debug.to_lowercase().contains("ab"), "{debug}");
    assert!(!debug.contains("171"), "{debug}");

    let copied = DataKey::from_slice(&[7; 32]).unwrap();
    assert_eq!(copied.as_bytes(), &[7; 32]);
    assert!(matches!(
        DataKey::from_slice(&[7; 31]),
        Err(SecretsError::Invalid(_))
    ));
}

#[test]
fn sealed_record_round_trips() {
    let only_current = SealedRecord::new(sealed(1), None);
    let bytes = only_current.to_bytes().unwrap();
    assert_eq!(bytes[0], 1);
    assert_eq!(SealedRecord::from_bytes(&bytes).unwrap(), only_current);

    let both = SealedRecord::new(sealed(2), Some(sealed(3)));
    let bytes = both.to_bytes().unwrap();
    let back = SealedRecord::from_bytes(&bytes).unwrap();
    assert_eq!(back, both);
    assert_eq!(back.current().wrapped().keyring(), "local");
    assert_eq!(back.current().nonce(), &[3; 24]);
    assert_eq!(
        back.previous().map(SealedSecret::created_at),
        Some(1_764_460_803)
    );

    // Truncated or padded encodings are refused, never half-read.
    assert!(SealedRecord::from_bytes(&bytes[..bytes.len() - 1]).is_err());
    let mut padded = bytes.clone();
    padded.push(0);
    assert!(SealedRecord::from_bytes(&padded).is_err());
    assert!(SealedRecord::from_bytes(&[]).is_err());
}

#[test]
fn sealed_secret_rewraps_in_place() {
    let rewrapped =
        sealed(1).with_wrapped(WrappedKey::new("local", "8899aabbccddeeff", vec![9; 72]));
    assert_eq!(rewrapped.wrapped().key_id(), "8899aabbccddeeff");
    assert_eq!(rewrapped.ciphertext(), sealed(1).ciphertext());
    assert_eq!(rewrapped.fingerprint(), sealed(1).fingerprint());
    let (current, previous) = SealedRecord::new(rewrapped.clone(), None).into_parts();
    assert_eq!((current, previous), (rewrapped, None));
}

#[test]
fn sealed_record_rejects_unknown_format() {
    let mut bytes = SealedRecord::new(sealed(1), None).to_bytes().unwrap();
    bytes[0] = 2;
    assert!(matches!(
        SealedRecord::from_bytes(&bytes),
        Err(SecretsError::Invalid(_))
    ));
}

fn any_sealed() -> impl Strategy<Value = SealedSecret> {
    (
        any::<u8>(),
        ".{0,12}",
        "[0-9a-f]{0,16}",
        prop::collection::vec(any::<u8>(), 0..80),
        prop::collection::vec(any::<u8>(), 0..32),
        prop::collection::vec(any::<u8>(), 0..120),
        any::<i64>(),
        "[0-9a-f]{0,16}",
    )
        .prop_map(|(format, keyring, key_id, wrapped, nonce, ct, at, fp)| {
            SealedSecret::new(
                format,
                WrappedKey::new(keyring, key_id, wrapped),
                nonce,
                ct,
                at,
                fp,
            )
        })
}

proptest! {
    #[test]
    fn sealed_record_from_bytes_never_panics(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        let _ = SealedRecord::from_bytes(&bytes);
        // Starting with the format byte makes the decoder go deeper.
        let mut framed = vec![1];
        framed.extend_from_slice(&bytes);
        let _ = SealedRecord::from_bytes(&framed);
    }

    #[test]
    fn valid_sealed_records_round_trip(current in any_sealed(), previous in prop::option::of(any_sealed())) {
        let record = SealedRecord::new(current, previous);
        let bytes = record.to_bytes().unwrap();
        prop_assert_eq!(SealedRecord::from_bytes(&bytes).unwrap(), record);
    }
}

#[test]
fn ports_are_object_safe() {
    fn takes(
        _: Option<&dyn SecretStorage>,
        _: Option<&dyn Keyring>,
        _: Option<&dyn Cipher>,
        _: Option<&dyn KeyDerivation>,
    ) {
    }
    takes(None, None, None, None);
}

#[test]
fn error_never_formats_values() {
    let errors = [
        SecretsError::NotFound,
        SecretsError::Unavailable("vault at 127.0.0.1:8200 refused".to_owned()),
        SecretsError::Tampered,
        SecretsError::KeyMismatch,
        SecretsError::Denied,
        SecretsError::Conflict,
        SecretsError::Invalid("bad name".to_owned()),
        SecretsError::Storage("the database failed".to_owned()),
        SecretsError::from(HookError::message("a callback threw")),
    ];
    for e in &errors {
        let display = e.to_string();
        let debug = format!("{e:?}");
        assert!(!display.is_empty());
        assert!(!display.contains(VALUE) && !debug.contains(VALUE));
        let _: &dyn std::error::Error = e;
    }
    assert!(matches!(errors[8], SecretsError::Hook(_)));
    // A bad name's error never echoes the name, which may be a mistyped value.
    let e = SecretName::new(VALUE).unwrap_err();
    assert!(!e.to_string().contains(VALUE) && !format!("{e:?}").contains(VALUE));
}
