use speedyspec_admin_members_contracts::{
    Access, Connection, DatabaseConnection, LinkRequest, MembersError, TokenConnection,
};

#[test]
fn link_request_debug_elides_email() {
    let r = LinkRequest {
        login: "ada".into(),
        email: "ada@example.test".into(),
        display_name: "Ada L".into(),
        existing: None,
    };
    let d = format!("{r:?}");
    assert!(d.contains("ada"));
    assert!(!d.contains("example.test"));
}

#[test]
fn storage_error_carries_only_its_description() {
    let secret = "hunter2-password";
    let e = MembersError::Storage("the member store failed".into());
    assert!(!format!("{e:?}").contains(secret));
    assert!(!e.to_string().contains(secret));
    let e = MembersError::Secrets("the secret store failed".into());
    assert!(!format!("{e:?}").contains(secret));
}

#[test]
fn connections_have_no_password_field() {
    let db = DatabaseConnection {
        host: "db".into(),
        database: "wp".into(),
        user: "u".into(),
        table_prefix: "wp_".into(),
        charset: None,
        collate: None,
        access: Access::ReadOnly,
    };
    let t = TokenConnection {
        admin_api: "https://a.test".into(),
        rest_root: "/wp-json/".into(),
    };
    let _ = (Connection::Database(db), Connection::Token(t));
}
