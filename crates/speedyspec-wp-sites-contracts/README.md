# speedyspec-wp-sites-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-wp-sites-contracts.svg)](https://crates.io/crates/speedyspec-wp-sites-contracts)
[![docs.rs](https://docs.rs/speedyspec-wp-sites-contracts/badge.svg)](https://docs.rs/speedyspec-wp-sites-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

WordPress's multisite contracts for the admin shell: a user's sites, site URLs and switching.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`sites`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/sites).

## What it gives you

- `MySites`: `blogs_of_user`, `site`, `home_url`, `rest_url`, `switch_to`, `restore` and `network_name` (provided, `None`).
- `UserSite`: a site's id and name.

Users are the users contracts' `UserId`. Whether a user is a super admin, and the current blog, come from
`speedyspec-wp-users-contracts` (`Capabilities::is_super_admin`, `Sites::current_blog_id`).
- `SiteMembership`, `Signups` (`SignupCheck`) and `LanguagePacks`: a user's membership, network signups and language
  packs, answering `UserError` for failures and `SiteError` for `WP_Error` entries.
- `keys::MY_SITES`, `keys::SITE_MEMBERSHIP`, `keys::SIGNUPS` and `keys::LANGUAGE_PACKS`: the container keys.

## Install

```sh
cargo add speedyspec-wp-sites-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_wp_sites_contracts::UserSite;

let site = UserSite { id: 1, name: "Main".to_owned() };
assert_eq!(site.clone(), site);
```

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
