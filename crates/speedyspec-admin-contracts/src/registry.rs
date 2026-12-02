//! The registries plugins and core register pages and routes in.

use std::rc::Rc;

use crate::{
    AdminContext, AdminError, AdminPage, AdminPath, AdminRoute, ComponentReplacement, HelpTab,
    RouteName, SlotModule,
};

/// The admin pages, their help, component replacements and slot modules (`register_admin_page()` and friends).
pub trait PageRegistry {
    /// Registers `page`; a page at the same path is replaced.
    fn register(&self, page: AdminPage) -> Result<(), AdminError>;
    /// Removes the page at `path`; remembered even when no page is there yet, so a page core registers later is
    /// skipped (see [`PageRegistry::was_unregistered`]).
    fn unregister(&self, path: &AdminPath) -> bool;
    /// Whether `path` was unregistered and not registered again since.
    fn was_unregistered(&self, path: &AdminPath) -> bool;
    fn get(&self, path: &AdminPath) -> Option<AdminPage>;
    /// In registration order.
    fn pages(&self) -> Vec<AdminPage>;
    /// Adds `tab`; `false` (nothing changes) when the page already has a tab with that id in that context.
    fn add_help_tab(&self, path: &AdminPath, tab: HelpTab) -> bool;
    fn remove_help_tab(&self, path: &AdminPath, id: &str, context: AdminContext) -> bool;
    /// By priority, then registration order.
    fn help_tabs(&self, path: &AdminPath, context: AdminContext) -> Vec<HelpTab>;
    fn set_help_sidebar(&self, path: &AdminPath, content: String, context: AdminContext);
    fn help_sidebar(&self, path: &AdminPath, context: AdminContext) -> Option<String>;
    fn add_replacement(&self, replacement: ComponentReplacement);
    fn replacements(&self) -> Vec<ComponentReplacement>;
    fn add_slot_module(&self, module: SlotModule);
    fn slot_modules(&self) -> Vec<SlotModule>;
}

/// The admin routes.
pub trait RouteRegistry {
    /// Registers `route`; a route with the same name is replaced. A pattern that does not compile is refused.
    fn register(&self, route: AdminRoute) -> Result<(), AdminError>;
    fn unregister(&self, name: &RouteName) -> bool;
    fn routes(&self) -> Vec<AdminRoute>;
    /// Changes on every registration change, so compiled route tables know when to rebuild.
    fn generation(&self) -> u64;
}

/// What registers an area's pages and routes: given both registries, it adds what that area contributes.
pub type Registrar = Rc<dyn Fn(&dyn PageRegistry, &dyn RouteRegistry)>;
