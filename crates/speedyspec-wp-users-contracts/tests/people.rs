//! The people ports the admin reads through: object safety, plain values, redaction and the container keys.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_users_contracts::{
    APPLICATION_PASSWORDS, ApplicationPassword, ApplicationPasswords, AuthorizeRequest,
    NewApplicationPassword, PASSWORD_RESET, PasswordReset, ROLE_WRITES, Redacted, RoleWrites,
    USER_SESSIONS, UserError, UserId, UserSessions, UserWriteError,
};

fn item() -> ApplicationPassword {
    ApplicationPassword {
        uuid: "u".into(),
        app_id: "a".into(),
        name: "n".into(),
        created: 1,
        last_used: None,
        last_ip: Some("127.0.0.1".into()),
    }
}

struct Fake;

impl UserSessions for Fake {
    fn destroy_others(&self, _user: UserId, _keep: &str) -> Result<(), UserError> {
        Ok(())
    }
    fn destroy_all(&self, _user: UserId) -> Result<(), UserError> {
        Ok(())
    }
}

impl ApplicationPasswords for Fake {
    fn available(&self) -> Result<bool, UserError> {
        Ok(true)
    }
    fn available_for_user(&self, user: UserId) -> Result<bool, UserError> {
        Ok(user == UserId(1))
    }
    fn list(&self, _user: UserId) -> Result<Vec<ApplicationPassword>, UserError> {
        Ok(vec![item()])
    }
    fn create(
        &self,
        _user: UserId,
        _name: &str,
        _app_id: &str,
    ) -> Result<Result<NewApplicationPassword, UserWriteError>, UserError> {
        Ok(Ok(NewApplicationPassword {
            password: Redacted::new(b"abcd".to_vec()),
            item: item(),
        }))
    }
    fn chunk(&self, password: &Redacted) -> Redacted {
        let groups: Vec<&[u8]> = password.expose().chunks(4).collect();
        Redacted::new(groups.join(&b' '))
    }
    fn validate_authorize(
        &self,
        _request: &AuthorizeRequest,
        _user: UserId,
    ) -> Result<Vec<UserWriteError>, UserError> {
        Ok(vec![UserWriteError {
            code: "c".into(),
            message: "m".into(),
            data: PhpValue::Null,
        }])
    }
}

impl PasswordReset for Fake {
    fn retrieve_password(&self, _login: &str) -> Result<Result<(), UserWriteError>, UserError> {
        Ok(Ok(()))
    }
}

impl RoleWrites for Fake {
    fn set_role(&self, _user: UserId, _role: &str) -> Result<(), UserError> {
        Ok(())
    }
}

#[test]
fn every_port_is_object_safe() {
    let sessions: &dyn UserSessions = &Fake;
    sessions.destroy_others(UserId(1), "v").unwrap();
    sessions.destroy_all(UserId(1)).unwrap();
    let apps: &dyn ApplicationPasswords = &Fake;
    assert!(apps.available().unwrap());
    assert!(!apps.available_for_user(UserId(2)).unwrap());
    assert_eq!(apps.list(UserId(1)).unwrap(), vec![item()]);
    let made = apps.create(UserId(1), "n", "a").unwrap().unwrap();
    assert_eq!(apps.chunk(&made.password).expose(), b"abcd");
    let request = AuthorizeRequest {
        app_name: "App".into(),
        app_id: "a".into(),
        success_url: "https://x/ok".into(),
        reject_url: "https://x/no".into(),
    };
    assert_eq!(request.clone(), request);
    assert_eq!(
        apps.validate_authorize(&request, UserId(1)).unwrap().len(),
        1
    );
    let reset: &dyn PasswordReset = &Fake;
    assert_eq!(reset.retrieve_password("ann").unwrap(), Ok(()));
    let roles: &dyn RoleWrites = &Fake;
    roles.set_role(UserId(1), "").unwrap();
}

#[test]
fn values_are_clone_debug_partial_eq() {
    let made = NewApplicationPassword {
        password: Redacted::new(b"abcd".to_vec()),
        item: item(),
    };
    assert_eq!(made.clone(), made);
    assert_eq!(item().clone(), item());
}

#[test]
fn chunked_password_stays_redacted() {
    let apps: &dyn ApplicationPasswords = &Fake;
    let chunked = apps.chunk(&Redacted::new(b"abcdefgh".to_vec()));
    assert_eq!(chunked.expose(), b"abcd efgh");
    let text = format!("{chunked:?}");
    assert!(!text.contains("abcd") && !text.contains("efgh"), "{text}");
    assert_eq!(text, "Redacted(..)");
}

#[test]
fn new_application_password_debug_redacts() {
    let made = NewApplicationPassword {
        password: Redacted::new(b"abcd".to_vec()),
        item: item(),
    };
    let text = format!("{made:?}");
    assert!(!text.contains("abcd"), "{text}");
    assert!(text.contains("Redacted(..)"), "{text}");
}

#[test]
fn keys_are_the_container_names() {
    assert_eq!(USER_SESSIONS, "SpeedySpec\\WpUsers\\UserSessions");
    assert_eq!(
        APPLICATION_PASSWORDS,
        "SpeedySpec\\WpUsers\\ApplicationPasswords"
    );
    assert_eq!(PASSWORD_RESET, "SpeedySpec\\WpUsers\\PasswordReset");
    assert_eq!(ROLE_WRITES, "SpeedySpec\\WpUsers\\RoleWrites");
}
