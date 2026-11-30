//! Admin pages: what `register_admin_page()` registers, with help tabs, component replacements and slot modules.

use std::fmt;
use std::rc::Rc;

use crate::{AdminCall, AdminError, AdminPath, AdminReply, ContractId, RouteName};

/// Where a help tab or help sidebar shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HelpContext {
    Site,
    Network,
    User,
}

/// One help tab of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct HelpTab {
    pub id: String,
    pub title: String,
    /// HTML.
    pub content: String,
    pub priority: i64,
    pub context: HelpContext,
}

/// Where a page sits in the menu.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuPlacement {
    /// `None`: a top-level item.
    pub parent: Option<AdminPath>,
    pub label: String,
    pub icon: Option<String>,
    pub position: Option<f64>,
    /// The menu item to mark current instead of this page's own.
    pub current: Option<AdminPath>,
}

/// A page's capability filter (`capability_callback`): given the registered capability, the one to check.
pub trait PageCapabilityFilter {
    fn capability(&self, capability: &str) -> String;
}

/// A page's data from something other than an admin route (a plugin's `data_callback`).
pub trait PageDataSource {
    fn data(&self, call: &AdminCall) -> Result<AdminReply, AdminError>;
}

/// Where the router gets a page's data.
#[derive(Clone)]
pub enum PageData {
    None,
    Route(RouteName),
    Source(Rc<dyn PageDataSource>),
}

impl fmt::Debug for PageData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PageData::None => f.write_str("None"),
            PageData::Route(route) => f.debug_tuple("Route").field(route).finish(),
            PageData::Source(_) => f.write_str("Source(..)"),
        }
    }
}

/// A registered admin page.
#[derive(Clone)]
pub struct AdminPage {
    pub path: AdminPath,
    pub title: String,
    pub capability: String,
    pub capability_filter: Option<Rc<dyn PageCapabilityFilter>>,
    pub component: ContractId,
    /// The script module that implements `component`; `None` for `core/…` components.
    pub module: Option<String>,
    pub menu: Option<MenuPlacement>,
    pub text_domains: Vec<String>,
    pub script_translations: Vec<String>,
    pub parts: Vec<ContractId>,
    pub data: PageData,
    pub writes: Vec<RouteName>,
    /// Query keys (with an optional value) that send the page to the classic screen.
    pub legacy_queries: Vec<(String, Option<String>)>,
}

impl fmt::Debug for AdminPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdminPage")
            .field("path", &self.path)
            .field("title", &self.title)
            .field("capability", &self.capability)
            .field("component", &self.component)
            .field("menu", &self.menu)
            .field("data", &self.data)
            .finish_non_exhaustive()
    }
}

/// A plugin's module that replaces a component contract.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentReplacement {
    pub contract: ContractId,
    pub module: String,
    /// The contract version the module implements.
    pub implements: String,
    pub priority: i64,
}

/// A plugin's module rendered in a component's slot.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotModule {
    pub contract: ContractId,
    pub slot: String,
    pub module: String,
    pub priority: i64,
}
