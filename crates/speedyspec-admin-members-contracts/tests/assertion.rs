use speedyspec_admin_members_contracts::{
    AssertedAccess, AssertionClaims, EffectiveRole, InstallationId, LinkRequest, MemberId,
};

fn claims() -> AssertionClaims {
    AssertionClaims {
        hub: InstallationId::parse("0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f").unwrap(),
        audience: InstallationId::parse("1f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f").unwrap(),
        hub_user: 3,
        member: MemberId::new(9).unwrap(),
        blog: Some(2),
        local_user: Some(-4),
        link: Some(LinkRequest {
            login: "ada".into(),
            email: "a@x.test".into(),
            display_name: "Ada".into(),
            existing: Some("old".into()),
        }),
        role: EffectiveRole::Role("editor".into()),
        access: AssertedAccess::ReadOnly,
        grant_revision: 5,
        admin_base: Some("/wp-admin/".into()),
        issued: 100,
        expires: 160,
        id: "jti-1".into(),
    }
}

#[test]
fn full_claims_use_the_wire_keys_and_round_trip() {
    let c = claims();
    let v = serde_json::to_value(&c).unwrap();
    let mut keys: Vec<_> = v.as_object().unwrap().keys().cloned().collect();
    keys.sort();
    let mut want = vec![
        "iss", "aud", "sub", "mem", "blg", "lu", "lnk", "rol", "acc", "grv", "abs", "iat", "exp",
        "jti",
    ];
    want.sort();
    assert_eq!(keys, want);
    assert_eq!(v["rol"], "editor");
    assert_eq!(v["acc"], "ro");
    assert_eq!(v["mem"], 9);
    assert_eq!(v["iss"], "0f8c2d4e-6a1b-4c3d-9e8f-0a1b2c3d4e5f");
    assert_eq!(serde_json::from_value::<AssertionClaims>(v).unwrap(), c);
}

#[test]
fn optional_claims_are_omitted_and_super_admin_is_a_string() {
    let mut c = claims();
    c.blog = None;
    c.local_user = None;
    c.link = None;
    c.admin_base = None;
    c.role = EffectiveRole::SuperAdmin;
    c.access = AssertedAccess::ReadWrite;
    let v = serde_json::to_value(&c).unwrap();
    let o = v.as_object().unwrap();
    for k in ["blg", "lu", "lnk", "abs"] {
        assert!(!o.contains_key(k), "{k}");
    }
    assert_eq!(v["rol"], "super-admin");
    assert_eq!(v["acc"], "rw");
    assert_eq!(serde_json::from_value::<AssertionClaims>(v).unwrap(), c);
}
