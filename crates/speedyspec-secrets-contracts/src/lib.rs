#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! SpeedySpec's Secrets API contracts: the storage, keyring and cipher ports, the sealed record and its errors.
//!
//! The shape follows WordPress's
//! [Proposal: A Secrets API for WordPress 7.2](https://make.wordpress.org/core/2026/08/25/proposal-a-secrets-api-for-wordpress-7-2/)
//! ([Trac #66187](https://core.trac.wordpress.org/ticket/66187)): named secrets, site and network scopes, CURRENT
//! and PREVIOUS versions, and a `Secret` value that never prints its plaintext. It differs in four ways:
//!
//! - **A Rust surface.** [`SecretsStore`] reads a secret and creates it once, so replicas converge on one value
//!   without coordinating; [`SECRETS_STORE`] is the key it binds under.
//! - **SpeedySpec names.** WordPress has not shipped the API, so nothing carries a `wp_` or `WP_` name; PHP sees
//!   `SpeedySpec\Secrets`.
//! - **A dedicated key, with no salt fallback.** The master key comes from `SPEEDYSPEC_SECRETS_KEY` or its own key
//!   file, never from salts, `wp-config.php` or auth keys.
//! - **Reads are not gated.** Capabilities gate writes only, so code with no user (cron, anonymous requests) can
//!   read its credentials.

#[cfg(feature = "conformance")]
pub mod conformance;
mod error;
mod keys;
mod name;
mod ports;
mod scope;
mod sealed;
mod secret;
mod store;

pub use error::SecretsError;
pub use keys::SECRETS_STORE;
pub use name::{MAX_NAME_LEN, SecretName};
pub use ports::{Cipher, KeyDerivation, Keyring, SecretStorage};
pub use scope::Scope;
pub use sealed::{RECORD_FORMAT, SealedRecord, SealedSecret, WrappedKey};
pub use secret::{DATA_KEY_LEN, DataKey, Secret, SecretVersion};
pub use store::SecretsStore;
/// The zeroizing wrapper [`Cipher::open`] and [`Secret::new`] use, re-exported so callers name the same version.
pub use zeroize::Zeroizing;
