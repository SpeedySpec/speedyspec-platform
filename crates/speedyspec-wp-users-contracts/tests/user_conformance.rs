//! The user repository suites over a `Vec`-backed repository, so the suites themselves are checked. Run with
//! `--features conformance`.
#![cfg(feature = "conformance")]

use speedyspec_wp_users_contracts::conformance::{
    user_extra_columns_suite, user_multisite_suite, user_repository_suite,
};
use std::cell::RefCell;

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_users_contracts::{
    Redacted, User, UserChanges, UserError, UserField, UserId, UserRepository,
};

struct VecRepo(RefCell<Vec<User>>);

fn bytes(value: &PhpValue) -> Vec<u8> {
    match value {
        PhpValue::Str(b) => b.clone(),
        PhpValue::Int(n) => n.to_string().into_bytes(),
        _ => Vec::new(),
    }
}

fn apply(user: &mut User, changes: &UserChanges) {
    for (column, value) in &changes.0 {
        let v = bytes(value);
        match column.as_slice() {
            b"user_login" => user.login = v,
            b"user_pass" => user.pass = Redacted::new(v),
            b"user_nicename" => user.nicename = v,
            b"user_email" => user.email = v,
            b"user_url" => user.url = v,
            b"user_registered" => user.registered = v,
            b"user_activation_key" => user.activation_key = Redacted::new(v),
            b"display_name" => user.display_name = v,
            _ => match user.extra.iter_mut().find(|(c, _)| c == column) {
                Some(slot) => slot.1 = Some(v),
                None => user.extra.push((column.clone(), Some(v))),
            },
        }
    }
}

impl UserRepository for VecRepo {
    fn engine(&self) -> String {
        "vec".into()
    }

    fn find_by(&self, field: UserField, value: &[u8]) -> Result<Option<User>, UserError> {
        Ok(self
            .0
            .borrow()
            .iter()
            .find(|u| match field {
                UserField::Id => u.id.0.to_string().as_bytes() == value,
                UserField::Login => u.login == value,
                UserField::Slug => u.nicename == value,
                UserField::Email => u.email == value,
            })
            .cloned())
    }

    fn find_many(&self, ids: &[UserId]) -> Result<Vec<User>, UserError> {
        Ok(self
            .0
            .borrow()
            .iter()
            .filter(|u| ids.contains(&u.id))
            .cloned()
            .collect())
    }

    fn insert(&self, row: &UserChanges) -> Result<UserId, UserError> {
        let mut rows = self.0.borrow_mut();
        let id = rows.iter().map(|u| u.id.0).max().unwrap_or(0) + 1;
        let mut user = speedyspec_wp_users_contracts::conformance::sample_user(id, b"");
        user.registered = Vec::new();
        user.pass = Redacted::default();
        apply(&mut user, row);
        rows.push(user);
        Ok(UserId(id))
    }

    fn update(&self, id: UserId, changes: &UserChanges) -> Result<(), UserError> {
        if let Some(user) = self.0.borrow_mut().iter_mut().find(|u| u.id == id) {
            apply(user, changes);
        }
        Ok(())
    }

    fn delete(&self, id: UserId) -> Result<bool, UserError> {
        let mut rows = self.0.borrow_mut();
        let before = rows.len();
        rows.retain(|u| u.id != id);
        Ok(rows.len() != before)
    }

    fn nicename_owner(&self, nicename: &[u8], login: &[u8]) -> Result<Option<UserId>, UserError> {
        Ok(self
            .0
            .borrow()
            .iter()
            .find(|u| u.nicename == nicename && u.login != login)
            .map(|u| u.id))
    }
}

#[test]
fn vec_repository_passes() {
    user_repository_suite(&|rows| Box::new(VecRepo(RefCell::new(rows.to_vec()))));
    user_extra_columns_suite(&|rows| Box::new(VecRepo(RefCell::new(rows.to_vec()))));
    user_multisite_suite(&|rows| Box::new(VecRepo(RefCell::new(rows.to_vec()))));
}
