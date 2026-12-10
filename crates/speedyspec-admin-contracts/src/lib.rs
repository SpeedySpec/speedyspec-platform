#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! The SpeedySpec admin API's contracts: admin pages, menus, admin routes and their registries.
//!
//! Patterns: Ports and Adapters (every trait here is a port; implementations live in speedyspec-server); Registry
//! ([`PageRegistry`], [`RouteRegistry`]); Composite ([`MenuTree`] of [`MenuEntry`]).

mod answers;
mod classic;
mod error;
mod ids;
mod menu;
mod origins;
mod page;
mod redirect;
mod registry;
mod route;
mod screen;
mod unavailable;
mod write;

pub use answers::{AnswerBuilders, AnswerFamily, BuiltAnswer, CoreBuilder};
pub use classic::{
    CapturedOutput, ClassicAdmin, ClassicEnvironment, FormPost, Interrupted, ScreenEntry,
    ScreenScope,
};
pub use error::AdminError;
pub use ids::{AdminPath, ComponentId, ContractId, RouteName};
pub use menu::{MenuEntry, MenuSource, MenuTree};
pub use origins::{AdminBase, AdminOrigins, OriginPattern};
pub use page::{
    AdminContext, AdminPage, ComponentReplacement, HelpTab, MenuPlacement, PageCapabilityFilter,
    PageData, PageDataSource, ScreenCallback, SlotModule,
};
pub use redirect::RedirectTarget;
pub use registry::{PageRegistry, Registrar, RouteRegistry};
pub use route::{AdminCall, AdminReply, AdminRoute, PlainRouteHandler, RouteHandler};
pub use screen::{CapturedAsset, CapturedAssets, ScreenRender};
pub use unavailable::{UNAVAILABLE_CODE, UNAVAILABLE_MESSAGE, unavailable_reply, with_unavailable};
pub use write::{
    BulkActions, BulkHandlers, BulkOutcome, BulkRun, DieCapture, PrivacyStep, StepEnd, WriteScope,
};

/// The admin API's REST namespace.
pub const NAMESPACE: &str = "ss-admin-api/v1";
