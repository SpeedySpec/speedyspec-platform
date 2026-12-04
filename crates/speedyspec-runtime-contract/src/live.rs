//! What the server and the runtime agree on for the admin API's live transports (WebSocket and WebTransport).

/// The WebSocket subprotocol and WebTransport protocol.
pub const SUBPROTOCOL: &str = "ss-jsonrpc.v1";
/// `bearer.<jwt>` is offered beside [`SUBPROTOCOL`] and never echoed.
pub const BEARER_PREFIX: &str = "bearer.";
/// Set on relay requests to the runtime: `websocket` or `webtransport`.
pub const LIVE_HEADER: &str = "X-SS-Live";
/// On the handshake: the app protocols offered, without the bearer.
pub const LIVE_PROTOCOLS_HEADER: &str = "X-SS-Live-Protocols";
/// On the handshake answer: the protocol the app accepts.
pub const LIVE_ACCEPT_HEADER: &str = "X-SS-Live-Accept";
/// The largest message in either direction: 1 MiB.
pub const MAX_MESSAGE: usize = 1 << 20;
/// How many calls one connection runs at once by default.
pub const DEFAULT_MAX_IN_FLIGHT: usize = 4;
/// Seconds of silence before a connection closes.
pub const IDLE_TIMEOUT_SECS: u64 = 120;
/// Seconds between pings.
pub const PING_SECS: u64 = 30;

/// Close codes; the same numbers close a WebTransport session.
pub mod close {
    /// The server is restarting.
    pub const RESTART: u16 = 1012;
    /// A message exceeded [`MAX_MESSAGE`](super::MAX_MESSAGE).
    pub const TOO_BIG: u16 = 1009;
    /// The protocol or message type is not supported.
    pub const UNSUPPORTED: u16 = 1003;
    /// An internal error.
    pub const INTERNAL: u16 = 1011;
    /// The credential is missing or no longer valid.
    pub const UNAUTHORIZED: u16 = 4401;
    /// The caller may not use the connection.
    pub const FORBIDDEN: u16 = 4403;
}

/// RFC 6750 `b64token`: letters, digits and `-._~+/`, then any `=` padding.
fn is_b64token(token: &str) -> bool {
    let body = token.trim_end_matches('=');
    !body.is_empty()
        && body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~+/".contains(&b))
}

/// The credential in an offered protocol list: `Some(jwt)` for `bearer.<jwt>`.
pub fn bearer_from_protocols<'a>(offered: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    offered
        .into_iter()
        .filter_map(|p| p.strip_prefix(BEARER_PREFIX))
        .find(|token| is_b64token(token))
}

/// The offered list without credentials, as sent to the app in [`LIVE_PROTOCOLS_HEADER`].
pub fn app_protocols<'a>(offered: impl IntoIterator<Item = &'a str>) -> Vec<&'a str> {
    offered
        .into_iter()
        .filter(|p| !p.starts_with(BEARER_PREFIX))
        .collect()
}
