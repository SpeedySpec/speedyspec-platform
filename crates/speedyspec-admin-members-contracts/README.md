# speedyspec-admin-members-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-admin-members-contracts.svg)](https://crates.io/crates/speedyspec-admin-members-contracts)
[![docs.rs](https://docs.rs/speedyspec-admin-members-contracts/badge.svg)](https://docs.rs/speedyspec-admin-members-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

SpeedySpec's connected-installations contracts: members, grants, links, connection secrets and the signed identity assertion.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** `admin-members`.

## What it gives you

- `MemberId` (`[1-9][0-9]*`, fits a `u64`) and `InstallationId` (a lowercase, hyphenated UUID).
- `Member`, `NewMember`, `Connection` (`Database` or `Token`), `NetworkFacts` and `SecretRef`. No connection holds a
  password: it lives in the Secrets API under the name a `SecretRef` gives.
- `Grant`, `Link`, and the identity assertion's `AssertionClaims`, `LinkRequest`, `EffectiveRole` and
  `AssertedAccess`, which serialize to the JWS payload's claim names.
- `MemberRegistry`, `MemberGrants`, `MemberLinks`, `ConnectionSecrets`, `AssertionSigner` and `MemberRoles`: the ports.
- `MembersError`, which never carries a driver message or a secret.

## Install

```sh
cargo add speedyspec-admin-members-contracts
```

## Requirements

Rust 1.99.

## Example

A member's secret is named after its installation id.

```rust
use speedyspec_admin_members_contracts::{InstallationId, SecretRef};

let id = InstallationId::parse("0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f")?;
assert_eq!(
    SecretRef::token(&id).name().as_str(),
    "member.0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f.token"
);
# Ok::<(), speedyspec_admin_members_contracts::MembersError>(())
```

## Where it fits

Implementations live in speedyspec-server and are bound in the service container under the keys in this crate
(`SpeedySpec\AdminMembers\MemberRegistry` and the others). An area with no implementation bound calls nothing.

**Ports:** `AssertionSigner`, `ConnectionSecrets`, `MemberGrants`, `MemberLinks`, `MemberRegistry`, `MemberRoles`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99. SpeedySpec's own version (ADR-028) is the PHP
runtime's major, not this crate's.

## License

MIT
