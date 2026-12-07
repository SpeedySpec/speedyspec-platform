use std::rc::Rc;

use speedyspec_admin_members_contracts::{
    ASSERTION_SIGNER, AssertionSigner, CONNECTION_SECRETS, ConnectionSecrets, MEMBER_GRANTS,
    MEMBER_LINKS, MEMBER_REGISTRY, MEMBER_ROLES, MemberGrants, MemberLinks, MemberRegistry,
    MemberRoles,
};

#[test]
fn keys_live_under_the_admin_members_namespace() {
    for k in [
        MEMBER_REGISTRY,
        MEMBER_GRANTS,
        MEMBER_LINKS,
        CONNECTION_SECRETS,
        ASSERTION_SIGNER,
        MEMBER_ROLES,
    ] {
        assert!(k.starts_with("SpeedySpec\\AdminMembers\\"), "{k}");
    }
    assert_eq!(MEMBER_REGISTRY, "SpeedySpec\\AdminMembers\\MemberRegistry");
}

#[test]
fn ports_are_object_safe() {
    fn _a(_: Rc<dyn MemberRegistry>, _: Rc<dyn MemberGrants>, _: Rc<dyn MemberLinks>) {}
    fn _b(_: Rc<dyn ConnectionSecrets>, _: Rc<dyn AssertionSigner>, _: Rc<dyn MemberRoles>) {}
}
