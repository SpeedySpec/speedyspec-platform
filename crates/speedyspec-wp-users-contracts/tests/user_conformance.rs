//! The user repository suites over a `Vec`-backed repository, so the suites themselves are checked. Run with
//! `--features conformance`.
#![cfg(feature = "conformance")]

use speedyspec_wp_users_contracts::conformance::{
    user_extra_columns_suite, user_multisite_suite, user_repository_suite,
};
use speedyspec_wp_users_contracts::{User, UserError, UserField, UserId, UserRepository};

struct VecRepo(Vec<User>);

impl UserRepository for VecRepo {
    fn engine(&self) -> String {
        "vec".into()
    }

    fn find_by(&self, field: UserField, value: &[u8]) -> Result<Option<User>, UserError> {
        Ok(self
            .0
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
            .iter()
            .filter(|u| ids.contains(&u.id))
            .cloned()
            .collect())
    }
}

#[test]
fn vec_repository_passes() {
    user_repository_suite(&|rows| Box::new(VecRepo(rows.to_vec())));
    user_extra_columns_suite(&|rows| Box::new(VecRepo(rows.to_vec())));
    user_multisite_suite(&|rows| Box::new(VecRepo(rows.to_vec())));
}
