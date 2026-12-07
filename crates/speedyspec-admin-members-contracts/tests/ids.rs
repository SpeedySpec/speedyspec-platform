use speedyspec_admin_members_contracts::{InstallationId, MemberId, SecretRef};

#[test]
fn member_id_accepts_canonical_numbers() {
    for (s, n) in [("1", 1), ("12", 12), ("18446744073709551615", u64::MAX)] {
        assert_eq!(MemberId::parse(s).unwrap().get(), n);
    }
}

#[test]
fn member_id_refuses_everything_else() {
    for s in [
        "",
        "0",
        "012",
        "+12",
        "-1",
        "1 ",
        " 1",
        "\u{FF11}\u{FF12}",
        "18446744073709551616",
        "1.0",
    ] {
        assert!(MemberId::parse(s).is_err(), "{s:?}");
    }
    assert!(MemberId::new(0).is_err());
    assert_eq!(MemberId::new(7).unwrap().get(), 7);
}

const ID: &str = "0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f";

#[test]
fn installation_id_round_trips_lowercase_hyphenated() {
    let id = InstallationId::parse(ID).unwrap();
    assert_eq!(id.as_str(), ID);
    assert_eq!(id.to_string(), ID);
}

#[test]
fn installation_id_refuses_other_forms() {
    for s in [
        "0F8C2D4E-6A1B-4C3D-9E8F-0A1B2C3D4E5F",
        "{0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f}",
        "0f8c2d4e6a1b4c3d9e8f0a1b2c3d4e5f",
        "0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5",
        "0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f0",
        "urn:uuid:0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f",
        "",
    ] {
        assert!(InstallationId::parse(s).is_err(), "{s:?}");
    }
}

#[test]
fn secret_refs_name_the_installation() {
    let id = InstallationId::parse(ID).unwrap();
    assert_eq!(
        SecretRef::db_password(&id).name().as_str(),
        format!("member.{ID}.db-password")
    );
    assert_eq!(
        SecretRef::token(&id).name().as_str(),
        format!("member.{ID}.token")
    );
}
