#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! A token is a bearer secret (`sst_` plus 43 base64url characters) that acts as one local user with limited
//! reach: a [`TokenScope`] names route patterns, read or write access and the blogs it covers. A hub verifies a
//! token through [`ApiTokens::verify`] and then asks [`scopes_allow`] about each call.
//!
//! The secret is a [`TokenSecret`]: zeroized on drop, never printed, shown once. `TokenError` carries fixed
//! descriptions only. This crate holds no implementation.

mod error;
mod keys;
mod ports;
mod scope;
mod token;

pub use error::{TokenError, TokenRejected};
pub use keys::API_TOKENS;
pub use ports::ApiTokens;
pub use scope::{BlogScope, TokenAccess, TokenScope, scopes_allow};
pub use token::{ApiToken, IssuedToken, TOKEN_PREFIX, TokenId, TokenSecret, VerifiedToken};
