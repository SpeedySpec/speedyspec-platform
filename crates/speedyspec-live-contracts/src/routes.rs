//! The admin routes the live transports answer at, and the router feature that names them.

/// The handshake route's name: `GET /live`.
pub const LIVE_ROUTE: &str = "ss-admin-api/live";
/// The frame route's name: `POST /live`, one JSON-RPC frame.
pub const LIVE_FRAME_ROUTE: &str = "ss-admin-api/live-frame";
/// The router manifest's `features` entry while the live routes are registered.
pub const LIVE_FEATURE: &str = "live";
