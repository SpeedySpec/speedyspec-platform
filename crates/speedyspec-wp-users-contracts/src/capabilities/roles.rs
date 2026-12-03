//! `WP_Roles`' and `WP_Role`'s properties as plain states, and the stored role definitions as typed entries.

use speedyspec_php_serialize::{PhpKey, PhpValue};

/// `WP_Roles`' properties, in the order the class declares them (class-wp-roles.php L29-L79). `site_id` is
/// protected; it is held the same way, and `get_object_vars()` from inside the class gives it in this place.
pub const ROLES_PROPERTIES: [&str; 6] = [
    "roles",
    "role_objects",
    "role_names",
    "role_key",
    "use_db",
    "site_id",
];

/// A `WP_Roles` object's properties, each as PHP holds it.
///
/// A plugin may assign anything to any property (`$wp_roles->roles['editor']['capabilities']['x'] = true`) and
/// WordPress keeps it, so every field is a [`PhpValue`]. The class is `#[AllowDynamicProperties]`, so a property it
/// doesn't declare is kept in [`dynamic`](Self::dynamic), in assignment order.
///
/// [`Default`] is the class's declared defaults. A plain value: it knows nothing about where it is stored.
#[derive(Debug, Clone, PartialEq)]
pub struct RolesState {
    /// `roles`: the role definitions, as the option stores them.
    pub roles: PhpValue,
    /// `role_objects`: a `WP_Role` per role.
    pub role_objects: PhpValue,
    /// `role_names`: each role's display name.
    pub role_names: PhpValue,
    /// `role_key`: the option holding the roles, `{$prefix}user_roles`.
    pub role_key: PhpValue,
    /// `use_db`: whether changes are written to the option.
    pub use_db: PhpValue,
    /// `site_id` (protected): the site the roles belong to.
    pub site_id: PhpValue,
    /// The properties the class does not declare, in assignment order.
    pub dynamic: Vec<(PhpKey, PhpValue)>,
}

impl Default for RolesState {
    fn default() -> Self {
        Self {
            roles: PhpValue::Null,
            role_objects: PhpValue::Array(Vec::new()),
            role_names: PhpValue::Array(Vec::new()),
            role_key: PhpValue::Null,
            use_db: PhpValue::Bool(true),
            site_id: PhpValue::Int(0),
            dynamic: Vec::new(),
        }
    }
}

impl RolesState {
    fn slot(&mut self, prop: &[u8]) -> Option<&mut PhpValue> {
        Some(match prop {
            b"roles" => &mut self.roles,
            b"role_objects" => &mut self.role_objects,
            b"role_names" => &mut self.role_names,
            b"role_key" => &mut self.role_key,
            b"use_db" => &mut self.use_db,
            b"site_id" => &mut self.site_id,
            _ => return None,
        })
    }

    fn declared(&self) -> [&PhpValue; 6] {
        [
            &self.roles,
            &self.role_objects,
            &self.role_names,
            &self.role_key,
            &self.use_db,
            &self.site_id,
        ]
    }

    /// `$wp_roles->$prop`: a declared property's value, or a dynamic one's; `None` for a property it lacks.
    pub fn get(&self, prop: &[u8]) -> Option<&PhpValue> {
        get(&ROLES_PROPERTIES, &self.declared(), &self.dynamic, prop)
    }

    /// `$wp_roles->$prop = $value`: a declared property's field, or a dynamic one replaced in place or appended.
    pub fn set(&mut self, prop: &[u8], value: PhpValue) {
        match self.slot(prop) {
            Some(field) => *field = value,
            None => set_dynamic(&mut self.dynamic, prop, value),
        }
    }

    /// `get_object_vars( $wp_roles )` from inside the class: the declared properties in [`ROLES_PROPERTIES`] order,
    /// then the dynamic ones.
    pub fn properties(&self) -> Vec<(PhpKey, PhpValue)> {
        properties(&ROLES_PROPERTIES, &self.declared(), &self.dynamic)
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

    /// The state as a `WP_Roles` object.
    pub fn to_php(&self) -> PhpValue {
        PhpValue::Object {
            class: "WP_Roles".into(),
            properties: self.properties(),
        }
    }
}

const ROLE_PROPERTIES: [&str; 2] = ["name", "capabilities"];

/// A `WP_Role` object's properties (class-wp-role.php L22-L37), each as PHP holds it, plus its dynamic ones.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleState {
    /// `name`: the role's name.
    pub name: PhpValue,
    /// `capabilities`: the role's capabilities, capability to grant.
    pub capabilities: PhpValue,
    /// The properties the class does not declare, in assignment order.
    pub dynamic: Vec<(PhpKey, PhpValue)>,
}

impl Default for RoleState {
    fn default() -> Self {
        Self {
            name: PhpValue::Null,
            capabilities: PhpValue::Null,
            dynamic: Vec::new(),
        }
    }
}

impl RoleState {
    /// `$role->$prop`.
    pub fn get(&self, prop: &[u8]) -> Option<&PhpValue> {
        get(
            &ROLE_PROPERTIES,
            &[&self.name, &self.capabilities],
            &self.dynamic,
            prop,
        )
    }

    /// `$role->$prop = $value`.
    pub fn set(&mut self, prop: &[u8], value: PhpValue) {
        match prop {
            b"name" => self.name = value,
            b"capabilities" => self.capabilities = value,
            _ => set_dynamic(&mut self.dynamic, prop, value),
        }
    }

    /// `get_object_vars( $role )`.
    pub fn properties(&self) -> Vec<(PhpKey, PhpValue)> {
        properties(
            &ROLE_PROPERTIES,
            &[&self.name, &self.capabilities],
            &self.dynamic,
        )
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

    /// The state as a `WP_Role` object.
    pub fn to_php(&self) -> PhpValue {
        PhpValue::Object {
            class: "WP_Role".into(),
            properties: self.properties(),
        }
    }
}

/// One stored role: `array( 'name' => …, 'capabilities' => … )`. A field the stored entry lacks is `Null`.
#[derive(Debug, Clone, PartialEq)]
pub struct RoleEntry {
    /// The display name, as stored.
    pub name: PhpValue,
    /// The capabilities, as stored.
    pub capabilities: PhpValue,
}

/// One site's role definitions, the `{$prefix}user_roles` option, in stored order, for Rust callers.
///
/// Reading is lenient, as `WP_Roles::init_roles()` is: a value that isn't an array is no roles, and an entry missing
/// a field gets `Null` for it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RoleSet(pub Vec<(PhpKey, RoleEntry)>);

impl RoleSet {
    /// The roles a stored option value holds.
    pub fn from_php(value: &PhpValue) -> RoleSet {
        let PhpValue::Array(items) = value else {
            return RoleSet::default();
        };
        RoleSet(
            items
                .iter()
                .map(|(key, entry)| {
                    let field = |name: &[u8]| match entry {
                        PhpValue::Array(fields) => fields
                            .iter()
                            .find(|(k, _)| matches!(k, PhpKey::Str(s) if s == name))
                            .map(|(_, v)| v.clone())
                            .unwrap_or(PhpValue::Null),
                        _ => PhpValue::Null,
                    };
                    (
                        key.clone(),
                        RoleEntry {
                            name: field(b"name"),
                            capabilities: field(b"capabilities"),
                        },
                    )
                })
                .collect(),
        )
    }

    /// The array WordPress stores: each entry as `array( 'name' => …, 'capabilities' => … )`.
    pub fn to_php(&self) -> PhpValue {
        PhpValue::Array(
            self.0
                .iter()
                .map(|(key, entry)| {
                    (
                        key.clone(),
                        PhpValue::Array(vec![
                            (PhpKey::Str(b"name".to_vec()), entry.name.clone()),
                            (
                                PhpKey::Str(b"capabilities".to_vec()),
                                entry.capabilities.clone(),
                            ),
                        ]),
                    )
                })
                .collect(),
        )
    }
}

fn key_is(key: &PhpKey, prop: &[u8]) -> bool {
    match key {
        PhpKey::Str(s) => s == prop,
        PhpKey::Int(i) => i.to_string().as_bytes() == prop,
    }
}

pub(crate) fn get<'a>(
    names: &[&str],
    declared: &[&'a PhpValue],
    dynamic: &'a [(PhpKey, PhpValue)],
    prop: &[u8],
) -> Option<&'a PhpValue> {
    if let Some(i) = names.iter().position(|p| p.as_bytes() == prop) {
        return Some(declared[i]);
    }
    dynamic
        .iter()
        .find(|(key, _)| key_is(key, prop))
        .map(|(_, value)| value)
}

pub(crate) fn set_dynamic(dynamic: &mut Vec<(PhpKey, PhpValue)>, prop: &[u8], value: PhpValue) {
    match dynamic.iter_mut().find(|(key, _)| key_is(key, prop)) {
        Some((_, slot)) => *slot = value,
        None => dynamic.push((PhpKey::Str(prop.to_vec()), value)),
    }
}

pub(crate) fn properties(
    names: &[&str],
    declared: &[&PhpValue],
    dynamic: &[(PhpKey, PhpValue)],
) -> Vec<(PhpKey, PhpValue)> {
    names
        .iter()
        .zip(declared)
        .map(|(name, value)| (PhpKey::Str(name.as_bytes().to_vec()), (*value).clone()))
        .chain(dynamic.iter().cloned())
        .collect()
}
