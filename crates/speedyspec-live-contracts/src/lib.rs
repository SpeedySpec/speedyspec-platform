#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! Patterns: Value Objects for the JSON-RPC 2.0 frame ([`RpcCall`], [`RpcReply`], [`Frame`]) and the resolved call
//! ([`ResolvedCall`], [`LiveOutcome`]); Ports and Adapters for [`LiveDispatch`] and [`LiveGuard`], which the runtime
//! implements and the server drives. The crate holds no parsing; the codec lives with the server.

mod ports;
mod rpc;

pub mod codes;
pub mod keys;
pub mod routes;

pub use ports::{LiveCredential, LiveDispatch, LiveGuard, LiveOutcome, ResolvedCall};
pub use rpc::{Frame, LiveParams, RpcCall, RpcError, RpcId, RpcReply};
