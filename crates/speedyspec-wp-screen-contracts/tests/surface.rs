//! The screens port is object-safe, its value is a plain value and its key is the one the container binds under.

use std::cell::RefCell;
use std::collections::BTreeMap;

use speedyspec_wp_screen_contracts::{ScreenInfo, Screens, keys};

fn info(id: &str) -> ScreenInfo {
    ScreenInfo {
        id: id.to_owned(),
        base: id.to_owned(),
        post_type: String::new(),
        taxonomy: String::new(),
    }
}

#[derive(Default)]
struct Fake {
    current: RefCell<Option<ScreenInfo>>,
}

impl Screens for Fake {
    fn set_current(
        &self,
        screen_id: &str,
        _query: &BTreeMap<String, String>,
        _hook_suffix: &str,
    ) -> Result<ScreenInfo, String> {
        if screen_id.is_empty() {
            return Err("no screen".to_owned());
        }
        let screen = info(screen_id);
        *self.current.borrow_mut() = Some(screen.clone());
        Ok(screen)
    }

    fn current(&self) -> Option<ScreenInfo> {
        self.current.borrow().clone()
    }

    fn restore(&self, previous: Option<ScreenInfo>) {
        *self.current.borrow_mut() = previous;
    }

    fn id_for_hook(&self, hook_suffix: &str) -> String {
        hook_suffix.to_owned()
    }
}

#[test]
fn the_port_is_object_safe_and_restores_the_previous_screen() {
    let screens: Box<dyn Screens> = Box::new(Fake::default());
    let previous = screens.current();
    let set = screens.set_current("edit-post", &BTreeMap::new(), "edit.php");
    assert_eq!(set.unwrap().id, "edit-post");
    assert_eq!(screens.current(), Some(info("edit-post")));
    assert!(screens.set_current("", &BTreeMap::new(), "").is_err());
    assert_eq!(screens.current(), Some(info("edit-post")));
    screens.restore(previous);
    assert_eq!(screens.current(), None);
    assert_eq!(screens.id_for_hook("edit.php"), "edit.php");
}

#[test]
fn the_value_is_clone_debug_and_equal() {
    let a = info("dashboard");
    assert_eq!(a.clone(), a);
    assert!(format!("{a:?}").contains("dashboard"));
}

#[test]
fn the_key_is_the_container_name() {
    assert_eq!(keys::SCREENS, "SpeedySpec\\WpScreen\\Screens");
}
