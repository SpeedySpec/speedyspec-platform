//! What the dashboard ports report.

use std::fmt;

/// A failure of the dashboard setup: a `die` or throwable the implementation caught. The route degrades.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DashboardError {
    /// A WordPress call died or threw.
    Failed {
        /// What was running: the function or hook.
        label: String,
        /// What it reported.
        detail: String,
    },
}

impl fmt::Display for DashboardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DashboardError::Failed { label, detail } => write!(f, "{label} failed: {detail}"),
        }
    }
}

impl std::error::Error for DashboardError {}

/// The `WP_Error` `WP_Community_Events::get_events()` returned.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EventsError {
    /// The events could not be fetched.
    Failed {
        /// The `WP_Error` code.
        code: String,
        /// The `WP_Error` message.
        message: String,
    },
}

impl fmt::Display for EventsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EventsError::Failed { code, message } => write!(f, "{code}: {message}"),
        }
    }
}

impl std::error::Error for EventsError {}

/// The `WP_Error` `fetch_feed()` returned.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FeedError {
    /// The feed could not be fetched.
    Failed {
        /// The `WP_Error` message.
        message: String,
    },
}

impl fmt::Display for FeedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FeedError::Failed { message } => f.write_str(message),
        }
    }
}

impl std::error::Error for FeedError {}
