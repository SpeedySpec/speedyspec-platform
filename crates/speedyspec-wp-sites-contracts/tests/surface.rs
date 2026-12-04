//! The sites port is object-safe, its value is a plain value and its key is the container's name.

use std::cell::RefCell;

use speedyspec_wp_sites_contracts::{MySites, UserSite, keys};
use speedyspec_wp_users_contracts::UserId;

fn site(id: u64) -> UserSite {
    UserSite {
        id,
        name: format!("Site {id}"),
    }
}

#[derive(Default)]
struct Fake {
    stack: RefCell<Vec<u64>>,
}

impl MySites for Fake {
    fn blogs_of_user(&self, user: UserId) -> Vec<UserSite> {
        if user == UserId(1) {
            vec![site(1), site(2)]
        } else {
            Vec::new()
        }
    }
    fn site(&self, id: u64) -> Option<UserSite> {
        (id <= 2).then(|| site(id))
    }
    fn home_url(&self, id: u64) -> String {
        format!("https://example.test/{id}/")
    }
    fn rest_url(&self, id: u64) -> String {
        format!("https://example.test/{id}/wp-json/")
    }
    fn switch_to(&self, id: u64) {
        self.stack.borrow_mut().push(id);
    }
    fn restore(&self) {
        self.stack.borrow_mut().pop();
    }
}

#[test]
fn the_port_is_object_safe() {
    let sites: Box<dyn MySites> = Box::new(Fake::default());
    assert_eq!(sites.blogs_of_user(UserId(1)), [site(1), site(2)]);
    assert!(sites.blogs_of_user(UserId(9)).is_empty());
    assert_eq!(sites.site(2), Some(site(2)));
    assert_eq!(sites.site(3), None);
    assert_eq!(sites.home_url(2), "https://example.test/2/");
    assert_eq!(sites.rest_url(2), "https://example.test/2/wp-json/");
    sites.switch_to(2);
    sites.restore();
}

#[test]
fn the_value_is_clone_debug_and_equal() {
    let a = site(7);
    assert_eq!(a.clone(), a);
    assert!(format!("{a:?}").contains("Site 7"));
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(keys::MY_SITES, "SpeedySpec\\WpSites\\MySites");
}

#[test]
fn network_name_defaults_to_none() {
    // `Fake` does not override it, so the provided body answers.
    let sites: Box<dyn MySites> = Box::new(Fake::default());
    assert_eq!(sites.network_name(), None);
}

mod people {
    use speedyspec_wp_sites_contracts::{
        LANGUAGE_PACKS, LanguagePacks, SIGNUPS, SITE_MEMBERSHIP, SignupCheck, Signups, SiteError,
        SiteMembership,
    };
    use speedyspec_wp_users_contracts::{UserError, UserId};

    fn err() -> SiteError {
        SiteError {
            code: "c".into(),
            message: "m".into(),
            field: Some("user_name".into()),
        }
    }

    struct Fake;

    impl SiteMembership for Fake {
        fn is_member(&self, user: UserId, blog: u64) -> Result<bool, UserError> {
            Ok(user == UserId(1) && blog == 1)
        }
        fn blogs_of_user(&self, _user: UserId) -> Result<Vec<u64>, UserError> {
            Ok(vec![1, 2])
        }
        fn remove_from_blog(&self, _user: UserId, _blog: u64) -> Result<bool, UserError> {
            Ok(true)
        }
        fn add_existing(
            &self,
            _user: UserId,
            role: &str,
        ) -> Result<Result<(), SiteError>, UserError> {
            Ok(if role.is_empty() { Err(err()) } else { Ok(()) })
        }
        fn is_large_network_users(&self) -> Result<bool, UserError> {
            Ok(false)
        }
    }

    impl Signups for Fake {
        fn validate_user(&self, login: &str, email: &str) -> Result<SignupCheck, UserError> {
            Ok(SignupCheck {
                login: login.into(),
                email: email.into(),
                errors: vec![err()],
            })
        }
        fn signup_user(&self, _l: &str, _e: &str, _b: u64, _r: &str) -> Result<(), UserError> {
            Ok(())
        }
        fn activation_key(&self, _l: &str, _e: &str) -> Result<Option<String>, UserError> {
            Ok(Some("key".into()))
        }
        fn activate(&self, key: &str) -> Result<Result<UserId, SiteError>, UserError> {
            Ok(if key == "key" {
                Ok(UserId(5))
            } else {
                Err(err())
            })
        }
    }

    impl LanguagePacks for Fake {
        fn can_install(&self) -> Result<bool, UserError> {
            Ok(true)
        }
        fn download(&self, locale: &str) -> Result<Option<String>, UserError> {
            Ok((locale == "de_DE").then(|| "de_DE".to_string()))
        }
    }

    #[test]
    fn the_people_ports_are_object_safe() {
        let m: &dyn SiteMembership = &Fake;
        assert!(m.is_member(UserId(1), 1).unwrap());
        assert!(!m.is_member(UserId(1), 2).unwrap());
        assert_eq!(m.blogs_of_user(UserId(1)).unwrap(), [1, 2]);
        assert!(m.remove_from_blog(UserId(1), 2).unwrap());
        assert_eq!(m.add_existing(UserId(1), "").unwrap(), Err(err()));
        assert_eq!(m.add_existing(UserId(1), "editor").unwrap(), Ok(()));
        assert!(!m.is_large_network_users().unwrap());
        let s: &dyn Signups = &Fake;
        assert_eq!(
            s.validate_user("a", "a@x.test").unwrap().errors,
            vec![err()]
        );
        s.signup_user("a", "a@x.test", 1, "editor").unwrap();
        assert_eq!(
            s.activation_key("a", "a@x.test").unwrap().as_deref(),
            Some("key")
        );
        assert_eq!(s.activate("key").unwrap(), Ok(UserId(5)));
        let l: &dyn LanguagePacks = &Fake;
        assert!(l.can_install().unwrap());
        assert_eq!(l.download("de_DE").unwrap().as_deref(), Some("de_DE"));
        assert_eq!(l.download("xx").unwrap(), None);
    }

    #[test]
    fn the_people_values_are_clone_debug_and_equal() {
        let check = SignupCheck {
            login: "a".into(),
            email: "e".into(),
            errors: vec![err()],
        };
        assert_eq!(check.clone(), check);
        assert!(format!("{check:?}").contains("user_name"));
        assert_eq!(err().clone(), err());
    }

    #[test]
    fn the_people_keys_are_the_container_names() {
        assert_eq!(SITE_MEMBERSHIP, "SpeedySpec\\WpSites\\SiteMembership");
        assert_eq!(SIGNUPS, "SpeedySpec\\WpSites\\Signups");
        assert_eq!(LANGUAGE_PACKS, "SpeedySpec\\WpSites\\LanguagePacks");
    }
}
