//! Where a route's current field values come from, for the three-way merge.

use std::collections::BTreeMap;
use std::rc::Rc;

use speedyspec_admin_contracts::{AdminCall, AdminError, RouteName};
use speedyspec_operation_contracts::Value;

/// Strategy: how one route's current values are read. Areas register theirs.
pub trait FieldSource {
    /// The resource the call edits, as `base.resource` names it (`option:blogname`, `user:7`).
    fn resource(&self, call: &AdminCall) -> String;

    /// The current values of `fields` for the call's resource; unknown names are omitted.
    fn current(
        &self,
        call: &AdminCall,
        fields: &[String],
    ) -> Result<BTreeMap<String, Value>, AdminError>;

    /// Whether `field` holds long text, merged line by line.
    fn long_text(&self, _field: &str) -> bool {
        false
    }
}

/// Registry of [`FieldSource`]s keyed by route name.
pub trait FieldSources {
    /// Registers `source` for `route`, replacing an earlier one.
    fn register(&self, route: RouteName, source: Rc<dyn FieldSource>);

    /// The source registered for `route`.
    fn source(&self, route: &RouteName) -> Option<Rc<dyn FieldSource>>;
}
