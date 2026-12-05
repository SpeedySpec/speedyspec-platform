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
fn storage_and_secrets_errors_show_exactly_their_description() {
    let e = MembersError::Storage("database unavailable");
    assert_eq!(e.to_string(), "storage failed: database unavailable");
    assert_eq!(format!("{e:?}"), "Storage(\"database unavailable\")");
    let e = MembersError::Secrets("secret store unavailable");
    assert_eq!(e.to_string(), "secrets failed: secret store unavailable");
    assert_eq!(format!("{e:?}"), "Secrets(\"secret store unavailable\")");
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
