//! `WP_User`'s properties as a plain state.

use std::fmt;

use speedyspec_php_serialize::{PhpKey, PhpValue};

use crate::capabilities::roles::{get, properties, set_dynamic};
use crate::users::write::{Hidden, is_secret};

/// `WP_User`'s properties, in the order the class declares them (class-wp-user.php L54-L112). `site_id` is private;
/// it is held the same way, and `get_object_vars()` from inside the class gives it in this place.
pub const USER_PROPERTIES: [&str; 8] = [
    "data", "ID", "caps", "cap_key", "roles", "allcaps", "filter", "site_id",
];

/// A `WP_User` object's properties, each as PHP holds it.
///
/// `data` is the `stdClass` the cache or the row gave, so a plugin's property on it survives. The class is
/// `#[AllowDynamicProperties]`, but its `__set` writes undeclared names into `data`; a property a subclass declares,
/// or one set from inside the class scope, is kept in [`dynamic`](Self::dynamic), in assignment order.
///
/// [`Default`] is the class's declared defaults. A plain value: it knows nothing about where it is stored. `Debug`
/// prints `data`'s `user_pass` and `user_activation_key` as `Redacted(..)`.
#[derive(Clone, PartialEq)]
pub struct UserState {
    /// `data`: the user's row, a `stdClass`.
    pub data: PhpValue,
    /// `ID`: the user's id, an int.
    pub id: PhpValue,
    /// `caps`: the roles and capabilities stored for the user on the site.
    pub caps: PhpValue,
    /// `cap_key`: the meta key the caps are stored under, `{$prefix}capabilities`.
    pub cap_key: PhpValue,
    /// `roles`: the user's role names.
    pub roles: PhpValue,
    /// `allcaps`: every capability the user has, from roles and caps.
    pub allcaps: PhpValue,
    /// `filter`: the `sanitize_user_field()` context reads use, or `null`.
    pub filter: PhpValue,
    /// `site_id` (private): the site the caps were read for.
    pub site_id: PhpValue,
    /// The other properties, in assignment order.
    pub dynamic: Vec<(PhpKey, PhpValue)>,
}

impl Default for UserState {
    fn default() -> Self {
        Self {
            data: PhpValue::Null,
            id: PhpValue::Int(0),
            caps: PhpValue::Array(Vec::new()),
            cap_key: PhpValue::Null,
            roles: PhpValue::Array(Vec::new()),
            allcaps: PhpValue::Array(Vec::new()),
            filter: PhpValue::Null,
            site_id: PhpValue::Int(0),
            dynamic: Vec::new(),
        }
    }
}

impl UserState {
    fn slot(&mut self, prop: &[u8]) -> Option<&mut PhpValue> {
        Some(match prop {
            b"data" => &mut self.data,
            b"ID" => &mut self.id,
            b"caps" => &mut self.caps,
            b"cap_key" => &mut self.cap_key,
            b"roles" => &mut self.roles,
            b"allcaps" => &mut self.allcaps,
            b"filter" => &mut self.filter,
            b"site_id" => &mut self.site_id,
            _ => return None,
        })
    }

    fn declared(&self) -> [&PhpValue; 8] {
        [
            &self.data,
            &self.id,
            &self.caps,
            &self.cap_key,
            &self.roles,
            &self.allcaps,
            &self.filter,
            &self.site_id,
        ]
    }

    /// A declared property's value, or a dynamic one's; `None` for a property it lacks. Names are case-sensitive, as
    /// PHP's properties are.
    pub fn get(&self, prop: &[u8]) -> Option<&PhpValue> {
        get(&USER_PROPERTIES, &self.declared(), &self.dynamic, prop)
    }

    /// A declared property's field, or a dynamic one replaced in place or appended.
    pub fn set(&mut self, prop: &[u8], value: PhpValue) {
        match self.slot(prop) {
            Some(field) => *field = value,
            None => set_dynamic(&mut self.dynamic, prop, value),
        }
    }

    /// `get_object_vars( $user )` from inside the class: the declared properties in [`USER_PROPERTIES`] order, then
    /// the dynamic ones.
    pub fn properties(&self) -> Vec<(PhpKey, PhpValue)> {
        properties(&USER_PROPERTIES, &self.declared(), &self.dynamic)
    }

    /// A state from an object's properties (any order).
    pub fn from_properties(properties: Vec<(PhpKey, PhpValue)>) -> Self {
        let mut state = Self::default();
        for (key, value) in properties {
            match key {
                PhpKey::Str(name) => state.set(&name, value),
                PhpKey::Int(_) => state.dynamic.push((key, value)),
            }
        }
        state
    }

    /// The state as a `WP_User` object.
    pub fn to_php(&self) -> PhpValue {
        PhpValue::Object {
            class: "WP_User".into(),
            properties: self.properties(),
        }
    }
}

/// `data` with its secret properties hidden.
struct RedactedData<'a>(&'a PhpValue);

impl fmt::Debug for RedactedData<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (class, entries) = match self.0 {
            PhpValue::Object { class, properties } => (Some(class), properties),
            PhpValue::Array(entries) => (None, entries),
            other => return other.fmt(f),
        };
        let mut list = f.debug_list();
        for (key, value) in entries {
            match key {
                PhpKey::Str(name) if is_secret(name) => list.entry(&(key, Hidden)),
                _ => list.entry(&(key, value)),
            };
        }
        if let Some(class) = class {
            list.entry(&("class", class));
        }
        list.finish()
    }
}

impl fmt::Debug for UserState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UserState")
            .field("data", &RedactedData(&self.data))
            .field("id", &self.id)
            .field("caps", &self.caps)
            .field("cap_key", &self.cap_key)
            .field("roles", &self.roles)
            .field("allcaps", &self.allcaps)
            .field("filter", &self.filter)
            .field("site_id", &self.site_id)
            .field("dynamic", &self.dynamic)
            .finish()
    }
}
