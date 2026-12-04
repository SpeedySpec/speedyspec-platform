#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! Personal data requests (`user_request` posts) and the exporter and eraser steps, as the admin's privacy screens
//! use them.
//!
//! Patterns: Ports and Adapters (every trait here is a port; implementations live in speedyspec-server); Repository
//! ([`UserRequests`]); Value Object ([`UserRequest`], [`RequestId`]).

mod personal_data;
mod policy;
mod requests;

pub mod keys;

pub use keys::{PERSONAL_DATA_PAGES, PRIVACY_POLICY, USER_REQUESTS};
pub use personal_data::{PersonalDataPages, StepEnded};
pub use policy::PrivacyPolicy;
pub use requests::{PortError, PrivacyError, RequestId, RequestType, UserRequest, UserRequests};
