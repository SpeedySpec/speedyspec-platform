//! Admin pages: what `register_admin_page()` registers, with help tabs, component replacements and slot modules.

use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

use crate::{AdminCall, AdminError, AdminPath, AdminReply, ComponentId, ContractId, RouteName};

/// Where an admin screen runs, and so where a help tab or help sidebar shows: the site admin, the network admin or
/// the user admin.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AdminContext {
    #[default]
    Site,
    Network,
    User,
}

impl AdminContext {
    /// The context named `s` (`site`, `network` or `user`), when it is one.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "site" => Some(AdminContext::Site),
            "network" => Some(AdminContext::Network),
            "user" => Some(AdminContext::User),
            _ => None,
        }
    }

    /// The context's name, as [`AdminContext::parse`] reads it.
    pub fn as_str(&self) -> &'static str {
        match self {
            AdminContext::Site => "site",
            AdminContext::Network => "network",
            AdminContext::User => "user",
        }
    }
}

/// One help tab of a page.
#[derive(Clone, Debug, PartialEq)]
pub struct HelpTab {
    pub id: String,
    pub title: String,
    /// HTML.
    pub content: String,
    pub priority: i64,
    pub context: AdminContext,
}

/// Where a page sits in the menu.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuPlacement {
    /// `None`: a top-level item.
    pub parent: Option<AdminPath>,
    /// `None`: unset. An entry already in the menu keeps its own label.
    pub label: Option<String>,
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

/// A callback a classic screen runs inside a screen scope (a page's `screen_setup`, `screen_scripts` or
/// `screen_render`), as the reference calls it: the scope's globals are set and the screen is current. It gets the
/// screen id and the request's query, as the reference passes them.
pub trait ScreenCallback {
    fn call(&self, screen_id: &str, query: &BTreeMap<String, String>) -> Result<(), AdminError>;
}

/// A registered admin page.
#[derive(Clone)]
pub struct AdminPage {
    pub path: AdminPath,
    pub title: String,
    pub capability: String,
    pub capability_filter: Option<Rc<dyn PageCapabilityFilter>>,
    pub component: ComponentId,
    /// The script module that implements `component`; `None` for `core/…` components.
    pub module: Option<String>,
    pub menu: Option<MenuPlacement>,
    /// The menu item to mark current on this page (`menu_current`), whether or not the page has a menu placement of
    /// its own: an edit screen with no item marks its list's (`comment.php?action=editcomment` marks
    /// `edit-comments.php`). The router answers it as `menuCurrent` when the page's data names none.
    pub menu_current: Option<AdminPath>,
    pub text_domains: Vec<String>,
    pub script_translations: Vec<String>,
    pub parts: Vec<ContractId>,
    pub data: PageData,
    pub writes: Vec<RouteName>,
    /// Query keys (with an optional value) that send the page to the classic screen.
    pub legacy_queries: Vec<(String, Option<String>)>,
    /// Runs when the classic screen for this page is set up, before its hooks.
    pub screen_setup: Option<Rc<dyn ScreenCallback>>,
    /// Runs when the classic screen's scripts and styles are collected.
    pub screen_scripts: Option<Rc<dyn ScreenCallback>>,
    /// Renders the classic screen's markup after `admin_enqueue_scripts` (what it prints is discarded where the screen
    /// assets are collected, so that the scripts its output queues are listed).
    pub screen_render: Option<Rc<dyn ScreenCallback>>,
}

impl fmt::Debug for AdminPage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AdminPage")
            .field("path", &self.path)
            .field("title", &self.title)
            .field("capability", &self.capability)
            .field("component", &self.component)
            .field("menu", &self.menu)
            .field("menu_current", &self.menu_current)
            .field("data", &self.data)
            .finish_non_exhaustive()
    }
}

/// A plugin's module that replaces a component contract.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentReplacement {
    pub contract: ComponentId,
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
