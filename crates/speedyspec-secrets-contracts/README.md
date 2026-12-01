# speedyspec-secrets-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-secrets-contracts.svg)](https://crates.io/crates/speedyspec-secrets-contracts)
[![docs.rs](https://docs.rs/speedyspec-secrets-contracts/badge.svg)](https://docs.rs/speedyspec-secrets-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

SpeedySpec's Secrets API contracts: the storage, keyring and cipher ports, the sealed record and its errors.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`secrets`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/secrets).

It follows the shape of WordPress's
[Proposal: A Secrets API for WordPress 7.2](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
([Trac #66187](https://core.trac.wordpress.org/ticket/66187)), under SpeedySpec's own names, with a dedicated
master key (no salt fallback) and reads that capabilities do not gate.

## What it gives you

- `SecretName` (validated `[a-z0-9_.-]`, 1 to 150 bytes), `Scope` (a site or a network) and `SecretVersion`
  (`Current` or `Previous`).
- `Secret`: the plaintext, zeroized on drop, with `reveal()` and `fingerprint()`; `Debug` shows only the
  fingerprint, and there is no `Display`, `Clone` or `Serialize`.
- `DataKey`: a zeroized 32-byte key whose `Debug` never shows it.
- `WrappedKey`, `SealedSecret` and `SealedRecord`, with a versioned byte encoding (`to_bytes`, `from_bytes`).
- `SecretsError`, which never carries plaintext and keeps a callback's PHP exception whole.
- Feature `conformance`: `storage_suite` and `keyring_suite`, the checks every adapter passes.

## Install

```sh
cargo add speedyspec-secrets-contracts
```

## Requirements

Rust 1.99.

## Example

A sealed record survives storage byte for byte, and `Debug` of a secret shows only its fingerprint.

```rust
use speedyspec_secrets_contracts::{SealedRecord, SealedSecret, Secret, WrappedKey};

let record = SealedRecord {
    current: SealedSecret {
        format: 1,
        wrapped: WrappedKey { keyring: "local".into(), key_id: "00112233".into(), bytes: vec![1; 72] },
        nonce: vec![2; 24],
        ciphertext: vec![3; 40],
        created_at: 1_764_460_800,
        fingerprint: "0123456789abcdef".into(),
    },
    previous: None,
};
assert_eq!(SealedRecord::from_bytes(&record.to_bytes()).unwrap(), record);

let secret = Secret::from_bytes(b"hunter2".to_vec()).with_fingerprint("0123456789abcdef");
assert_eq!(format!("{secret:?}"), "Secret(fp=0123456789abcdef)");
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container (`speedyspec-container`). Bind
your own by implementing a port and binding it in their place; a PHP implementation replaces it through the
seam's PHP twin (`SpeedySpec\Secrets\SecretStorage`, `SpeedySpec\Secrets\Keyring`).

**Ports:** `Cipher`, `Keyring`, `SecretStorage`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
