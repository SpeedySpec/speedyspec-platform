//! A secret never prints: not alone, not inside the credentials or constants that hold it.

use speedyspec_wp_filesystem_contracts::{
    ConnectionType, FsConstants, FsCredentials, LoopbackAuth, Secret,
};

const SECRET: &str = "hunter2-long";

#[test]
fn debug_never_prints_secrets() {
    let credentials = FsCredentials {
        hostname: "ftp.example.test".to_owned(),
        port: Some(21),
        username: "deploy".to_owned(),
        password: Secret::new(SECRET.to_owned()),
        public_key: Secret::new(SECRET.to_owned()),
        private_key: Secret::new(SECRET.to_owned()),
        connection_type: ConnectionType::Ftps,
    };
    let constants = FsConstants {
        ftp_host: Some("ftp.example.test".to_owned()),
        ftp_user: Some("deploy".to_owned()),
        ftp_pass: Some(Secret::new(SECRET.to_owned())),
        ftp_pubkey: Some(Secret::new(SECRET.to_owned())),
        ftp_prikey: Some(Secret::new(SECRET.to_owned())),
        ftp_ssl: true,
        ftp_ssh: false,
        fs_method: None,
    };
    let loopback = LoopbackAuth {
        cookie_name: "wordpress_logged_in_x".to_owned(),
        cookie_value: Secret::new(SECRET.to_owned()),
    };
    for text in [
        format!("{credentials:?}"),
        format!("{credentials:#?}"),
        format!("{constants:?}"),
        format!("{constants:#?}"),
        format!("{loopback:?}"),
        format!("{loopback:#?}"),
        format!("{:?}", Secret::new(SECRET.to_owned())),
    ] {
        assert!(!text.contains("hunter2"), "leaked: {text}");
        assert!(text.contains("[redacted]"), "no marker: {text}");
    }
    // The non-secret fields still show, so the output stays useful.
    assert!(format!("{credentials:?}").contains("ftp.example.test"));
    assert!(format!("{constants:?}").contains("deploy"));
}

#[test]
fn a_secret_exposes_its_text_only_on_request() {
    assert_eq!(Secret::new(SECRET.to_owned()).as_str(), SECRET);
}
