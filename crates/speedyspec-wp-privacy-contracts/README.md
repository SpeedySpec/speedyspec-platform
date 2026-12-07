# speedyspec-wp-privacy-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-privacy-contracts.svg)](https://crates.io/crates/speedyspec-wp-privacy-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-privacy-contracts/badge.svg)](https://docs.rs/speedyspec-wp-privacy-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's privacy contracts for the admin: personal data requests and the export and erasure steps.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`privacy`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/privacy).

## What it gives you

- `UserRequests`: create, send, resend, complete, read and clean up personal data requests (`RequestId`,
  `RequestType`, `UserRequest`, `PrivacyError`).
- `PersonalDataPages`: core's export and erasure step filters and its default exporters and erasers (`StepEnded`).
- `PortError`: a failure the ports cannot hide.
- `keys::USER_REQUESTS` and `keys::PERSONAL_DATA_PAGES`: the container keys.

Deleting a request stays `PostWrites::delete( id, true )` from the posts contracts.

## Install

```sh
cargo add speedyspec-wp-privacy-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_privacy_contracts::RequestType;

assert_eq!(RequestType::parse("remove_personal_data"), Some(RequestType::Erase));
assert_eq!(RequestType::parse("other"), None);
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
