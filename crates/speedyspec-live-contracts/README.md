# speedyspec-live-contracts

[![crates.io](https://img.shields.io/crates/v/speedyspec-live-contracts.svg)](https://crates.io/crates/speedyspec-live-contracts)
[![docs.rs](https://docs.rs/speedyspec-live-contracts/badge.svg)](https://docs.rs/speedyspec-live-contracts)
![MIT](https://img.shields.io/badge/license-MIT-blue.svg)

The admin API's live transports: JSON-RPC 2.0 values and the runtime's dispatch and guard ports.

Part of the [SpeedySpec platform](https://github.com/SpeedySpec/speedyspec-platform).
**Role:** contracts. **Seam:** [`admin`](https://github.com/SpeedySpec/speedyspec-guide/tree/main/seams/admin).

## What it gives you

- `RpcCall`, `LiveParams`, `RpcId`, `RpcError`, `RpcReply` and `Frame`: the JSON-RPC 2.0 values of one frame.
- `ResolvedCall` and `LiveOutcome`: a call resolved to an admin route, and what the route answered.
- `LiveDispatch` and `LiveGuard`: the ports the runtime binds to run a call and to re-check its credential.
- `LiveCredential`: the credential a frame arrived with; its `Debug` never prints the secret.
- `codes`: the JSON-RPC and SpeedySpec error codes; `keys`: the container keys.

## Install

```sh
cargo add speedyspec-live-contracts
```

## Requirements

Rust 1.99.

## Example

```rust
use speedyspec_live_contracts::{RpcId, RpcReply, codes};
use speedyspec_operation_contracts::Value;

let reply = RpcReply::Result { id: RpcId::Number(1), result: Value::Bool(true) };
assert!(matches!(reply.to_value(), Value::Map(_)));
assert_eq!(codes::PARSE_ERROR, -32700);
```

## Where it fits

The server speaks WebSocket and WebTransport and parses frames; the PHP runtime binds `LiveDispatch` and
`LiveGuard`. Server and runtime agree on names and limits in `speedyspec-runtime-contract`.

## Versioning

SemVer, 0.x: a minor version may break the API. MSRV is Rust 1.99.

## License

MIT
