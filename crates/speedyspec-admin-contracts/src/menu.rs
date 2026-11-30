//! The admin menu: a tree of entries, and the sources it is built from.

use speedyspec_operation_contracts::Value;

use crate::{AdminError, AdminPath};

/// One menu item: a page, or a parent with children (Composite).
#[derive(Clone, Debug, PartialEq)]
pub struct MenuEntry {
    pub path: AdminPath,
    /// Plain text.
    pub label: String,
    /// A dashicon name, image URL or data URI.
    pub icon: Option<String>,
    /// The bubble count (updates, pending comments).
    pub count: Option<u32>,
    /// What the current user needs to see it.
    pub capability: String,
    pub position: Option<f64>,
    pub children: Vec<MenuEntry>,
}

impl MenuEntry {
    /// The entry as the router serves it: `{path, label, icon, count, children}`.
    pub fn to_value(&self) -> Value {
        Value::map([
            ("path", Value::from(self.path.as_str())),
            ("label", Value::from(self.label.as_str())),
            (
                "icon",
                self.icon.as_deref().map_or(Value::Null, Value::from),
            ),
            (
                "count",
                self.count.map_or(Value::Null, |c| Value::Int(i64::from(c))),
            ),
            (
                "children",
                Value::List(self.children.iter().map(MenuEntry::to_value).collect()),
            ),
        ])
    }
}

/// The built menu, top level first.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct MenuTree(pub Vec<MenuEntry>);

impl MenuTree {
    /// The menu as the router serves it.
    pub fn to_value(&self) -> Value {
        Value::List(self.0.iter().map(MenuEntry::to_value).collect())
    }
}

/// Where menu entries come from: registered pages, the classic `$menu`/`$submenu`.
pub trait MenuSource {
    /// This source's entries for `user`, before capability pruning.
    fn entries(&self, user: Option<u64>) -> Result<Vec<MenuEntry>, AdminError>;
}
