use speedyspec_secrets_contracts::{
    Cipher, DataKey, Keyring, Scope, SealedRecord, SealedSecret, Secret, SecretName, SecretStorage,
    SecretVersion, SecretsError, WrappedKey,
};
use speedyspec_wp_hooks_contracts::HookError;

const VALUE: &str = "Sk-Live Hunter2!";

fn sealed(tag: u8) -> SealedSecret {
    SealedSecret {
        format: 1,
        wrapped: WrappedKey {
            keyring: "local".to_owned(),
            key_id: "0011223344556677".to_owned(),
            bytes: vec![tag; 72],
        },
        nonce: vec![tag.wrapping_add(1); 24],
        ciphertext: vec![tag.wrapping_add(2); 41],
        created_at: 1_764_460_800 + i64::from(tag),
        fingerprint: "0123456789abcdef".to_owned(),
    }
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
    let s = Secret::from_bytes(VALUE.as_bytes().to_vec()).with_fingerprint("0123456789abcdef");
    assert_eq!(s.reveal(), VALUE.as_bytes());
    assert_eq!(s.fingerprint(), "0123456789abcdef");
    let debug = format!("{s:?}");
    assert!(!debug.contains(VALUE), "{debug}");
    assert_eq!(debug, "Secret(fp=0123456789abcdef)");
    assert!(!format!("{s:#?}").contains(VALUE));
}

#[test]
fn data_key_debug_hides_bytes() {
    let key = DataKey::from_bytes([0xAB; 32]);
    assert_eq!(key.as_bytes(), &[0xAB; 32]);
    let debug = format!("{key:?}");
    assert!(!debug.to_lowercase().contains("ab"), "{debug}");
    assert!(!debug.contains("171"), "{debug}");
}

#[test]
fn sealed_record_round_trips() {
    let only_current = SealedRecord {
        current: sealed(1),
        previous: None,
    };
    let bytes = only_current.to_bytes();
    assert_eq!(bytes[0], 1);
    assert_eq!(SealedRecord::from_bytes(&bytes).unwrap(), only_current);

    let both = SealedRecord {
        current: sealed(2),
        previous: Some(sealed(3)),
    };
    let bytes = both.to_bytes();
    assert_eq!(SealedRecord::from_bytes(&bytes).unwrap(), both);

    // Truncated or padded encodings are refused, never half-read.
    assert!(SealedRecord::from_bytes(&bytes[..bytes.len() - 1]).is_err());
    let mut padded = bytes.clone();
    padded.push(0);
    assert!(SealedRecord::from_bytes(&padded).is_err());
    assert!(SealedRecord::from_bytes(&[]).is_err());
}

#[test]
fn sealed_record_rejects_unknown_format() {
    let mut bytes = SealedRecord {
        current: sealed(1),
        previous: None,
    }
    .to_bytes();
    bytes[0] = 2;
    assert!(matches!(
        SealedRecord::from_bytes(&bytes),
        Err(SecretsError::Invalid(_))
    ));
}

#[test]
fn ports_are_object_safe() {
    fn takes(_: Option<&dyn SecretStorage>, _: Option<&dyn Keyring>, _: Option<&dyn Cipher>) {}
    takes(None, None, None);
}

#[test]
fn error_never_formats_values() {
    let errors = [
        SecretsError::NotFound,
        SecretsError::Unavailable("vault at 127.0.0.1:8200 refused".to_owned()),
        SecretsError::Tampered,
        SecretsError::KeyMismatch,
        SecretsError::Denied,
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
    assert!(matches!(errors[7], SecretsError::Hook(_)));
    // A bad name's error never echoes the name, which may be a mistyped value.
    let e = SecretName::new(VALUE).unwrap_err();
    assert!(!e.to_string().contains(VALUE) && !format!("{e:?}").contains(VALUE));
}
