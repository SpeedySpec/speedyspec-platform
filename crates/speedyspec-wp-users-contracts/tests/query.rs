//! The user query and count contracts: the keys name their traits, the seven traits are object safe, the state's
//! defaults are WordPress 7.2-RC2's, and phase 3's implementors of `Sites`, `Notices` and `Formatting` still compile.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;
use speedyspec_wp_users_contracts::{
    ACTION_COUNTS, ActionCounts, COUNT_SCHEDULE, CountSchedule, Formatting, Notices, SQL_TEXT,
    Sites, SqlText, USER_COUNTS, USER_QUERIES, USER_QUERY_CLAUSES, USER_QUERY_POSTS,
    USER_QUERY_PROPERTIES, UserCounts, UserError, UserQueries, UserQueryClauses, UserQueryPosts,
    UserQueryState,
};

#[test]
fn keys_name_their_traits() {
    let prefix = "SpeedySpec\\WpUsers\\";
    assert_eq!(USER_QUERIES, format!("{prefix}UserQueries"));
    assert_eq!(USER_COUNTS, format!("{prefix}UserCounts"));
    assert_eq!(USER_QUERY_CLAUSES, format!("{prefix}UserQueryClauses"));
    assert_eq!(USER_QUERY_POSTS, format!("{prefix}UserQueryPosts"));
    assert_eq!(SQL_TEXT, format!("{prefix}SqlText"));
    assert_eq!(ACTION_COUNTS, format!("{prefix}ActionCounts"));
    assert_eq!(COUNT_SCHEDULE, format!("{prefix}CountSchedule"));
}

struct Nothing;

impl UserQueries for Nothing {
    fn fill_query_vars(&self, args: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(args.clone())
    }
    fn prepare_query(
        &self,
        _: &mut UserQueryState,
        _: &HookValue,
        _: &PhpValue,
    ) -> Result<(), UserError> {
        Ok(())
    }
    fn query(&self, _: &mut UserQueryState, _: &HookValue) -> Result<(), UserError> {
        Ok(())
    }
    fn get_search_sql(
        &self,
        _: &PhpValue,
        _: &PhpValue,
        _: &PhpValue,
    ) -> Result<Vec<u8>, UserError> {
        Ok(Vec::new())
    }
    fn parse_orderby(&self, _: &mut UserQueryState, _: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(b"user_login".to_vec()))
    }
    fn get_users(&self, _: &PhpValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Array(Vec::new()))
    }
}

impl UserCounts for Nothing {
    fn count_users(&self, _: &PhpValue, _: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Array(Vec::new()))
    }
    fn get_user_count(&self, _: &PhpValue) -> Result<i64, UserError> {
        Ok(0)
    }
    fn is_large_user_count(&self, _: &PhpValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Bool(false))
    }
    fn maybe_update_user_counts(&self, _: &PhpValue) -> Result<HookValue, UserError> {
        Ok(HookValue::Bool(false))
    }
    fn update_user_counts(&self, _: &PhpValue) -> Result<bool, UserError> {
        Ok(false)
    }
    fn schedule_update_user_counts(&self) -> Result<(), UserError> {
        Ok(())
    }
    fn users_with_no_role(&self, _: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Array(Vec::new()))
    }
    fn count_user_posts(
        &self,
        _: &PhpValue,
        _: &PhpValue,
        _: &PhpValue,
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Str("0".into()))
    }
    fn count_many_users_posts(
        &self,
        _: &PhpValue,
        _: &PhpValue,
        _: &PhpValue,
    ) -> Result<HookValue, UserError> {
        Ok(HookValue::Array(Vec::new()))
    }
}

impl UserQueryClauses for Nothing {
    fn new_meta_query(&self) -> Result<HookValue, UserError> {
        Ok(HookValue::Bool(false))
    }
    fn meta_parse_query_vars(&self, _: &HookValue, _: &PhpValue) -> Result<(), UserError> {
        Ok(())
    }
    fn meta_queries(&self, _: &HookValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Array(Vec::new()))
    }
    fn set_meta_queries(&self, _: &HookValue, _: &PhpValue) -> Result<(), UserError> {
        Ok(())
    }
    fn meta_get_sql(&self, _: &HookValue, _: &[u8], _: &HookValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Bool(false))
    }
    fn meta_has_or_relation(&self, _: &HookValue) -> Result<bool, UserError> {
        Ok(false)
    }
    fn meta_clauses(&self, _: &HookValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Array(Vec::new()))
    }
    fn date_query_sql(&self, _: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }
}

impl UserQueryPosts for Nothing {
    fn posts_by_author_sql(
        &self,
        _: &PhpValue,
        _: bool,
        _: &PhpValue,
        _: &PhpValue,
    ) -> Result<Vec<u8>, UserError> {
        Ok(b"WHERE 1 = 0".to_vec())
    }
    fn public_post_types(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Array(Vec::new()))
    }
}

impl SqlText for Nothing {
    fn placeholder_escape(&self) -> Vec<u8> {
        Vec::new()
    }
    fn remove_placeholder_escape(&self, text: &[u8]) -> Result<Vec<u8>, UserError> {
        Ok(text.to_vec())
    }
    fn esc_sql(&self, data: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(data.clone())
    }
}

impl ActionCounts for Nothing {
    fn did_action(&self, _: &str) -> Result<i64, UserError> {
        Ok(0)
    }
}

impl CountSchedule for Nothing {
    fn next_scheduled(&self, _: &str) -> Result<HookValue, UserError> {
        Ok(HookValue::Bool(false))
    }
    fn schedule_event(&self, _: i64, _: &str, _: &str) -> Result<HookValue, UserError> {
        Ok(HookValue::Bool(false))
    }
    fn installing(&self) -> Result<bool, UserError> {
        Ok(false)
    }
    fn time(&self) -> i64 {
        0
    }
}

#[test]
fn traits_are_object_safe() {
    let queries: Box<dyn UserQueries> = Box::new(Nothing);
    let counts: Box<dyn UserCounts> = Box::new(Nothing);
    let clauses: Box<dyn UserQueryClauses> = Box::new(Nothing);
    let posts: Box<dyn UserQueryPosts> = Box::new(Nothing);
    let sql: Box<dyn SqlText> = Box::new(Nothing);
    let actions: Box<dyn ActionCounts> = Box::new(Nothing);
    let schedule: Box<dyn CountSchedule> = Box::new(Nothing);
    assert!(queries.get_users(&PhpValue::Null).is_ok());
    assert_eq!(counts.get_user_count(&PhpValue::Null).unwrap(), 0);
    assert!(!clauses.meta_has_or_relation(&HookValue::Null).unwrap());
    assert_eq!(
        posts
            .posts_by_author_sql(&PhpValue::Null, true, &PhpValue::Null, &PhpValue::Null)
            .unwrap(),
        b"WHERE 1 = 0"
    );
    assert!(sql.placeholder_escape().is_empty());
    assert_eq!(actions.did_action("plugins_loaded").unwrap(), 0);
    assert!(!schedule.installing().unwrap());
}

fn key(name: &str) -> PhpKey {
    PhpKey::Str(name.as_bytes().to_vec())
}

#[test]
fn state_defaults_match_wordpress() {
    let state = UserQueryState::default();
    assert_eq!(state.query_vars, PhpValue::Array(Vec::new()));
    assert_eq!(state.results, PhpValue::Null);
    assert_eq!(state.total_users, PhpValue::Int(0));
    assert_eq!(state.meta_query, PhpValue::Bool(false));
    assert_eq!(state.request, PhpValue::Null);
    assert_eq!(
        state.compat_fields,
        PhpValue::Array(vec![
            (PhpKey::Int(0), PhpValue::Str(b"results".to_vec())),
            (PhpKey::Int(1), PhpValue::Str(b"total_users".to_vec())),
        ])
    );
    assert_eq!(state.query_fields, PhpValue::Null);
    assert_eq!(state.query_from, PhpValue::Null);
    assert_eq!(state.query_where, PhpValue::Null);
    assert_eq!(state.query_orderby, PhpValue::Null);
    assert_eq!(state.query_limit, PhpValue::Null);
    assert_eq!(
        USER_QUERY_PROPERTIES,
        [
            "query_vars",
            "results",
            "total_users",
            "meta_query",
            "request",
            "compat_fields",
            "query_fields",
            "query_from",
            "query_where",
            "query_orderby",
            "query_limit",
        ]
    );
}

struct OldSites {
    multisite: bool,
    blog: u64,
}

impl Sites for OldSites {
    fn is_multisite(&self) -> Result<bool, UserError> {
        Ok(self.multisite)
    }
    fn current_blog_id(&self) -> Result<u64, UserError> {
        Ok(self.blog)
    }
    fn blog_prefix(&self, _: u64) -> Result<Vec<u8>, UserError> {
        Ok(b"wp_".to_vec())
    }
    fn blog_option(&self, _: u64, _: &[u8], default: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(default.clone())
    }
    fn update_blog_option(&self, _: u64, _: &[u8], _: &PhpValue) -> Result<bool, UserError> {
        Ok(false)
    }
}

struct OldNotices;

impl Notices for OldNotices {
    fn doing_it_wrong(&self, _: &str, _: &str, _: &str) -> Result<(), UserError> {
        Ok(())
    }
    fn deprecated_function(&self, _: &str, _: &str, _: &str) -> Result<(), UserError> {
        Ok(())
    }
    fn deprecated_hook(&self, _: &str, _: &str, _: &str) -> Result<(), UserError> {
        Ok(())
    }
}

struct OldFormatting;

impl Formatting for OldFormatting {
    fn sanitize_user(&self, name: &PhpValue, _: bool) -> Result<PhpValue, UserError> {
        Ok(name.clone())
    }
    fn esc_html(&self, text: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(text.clone())
    }
    fn esc_attr(&self, text: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(text.clone())
    }
    fn esc_url(&self, url: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(url.clone())
    }
    fn esc_js(&self, text: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(text.clone())
    }
    fn sanitize_title(&self, title: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(title.clone())
    }
    fn is_email(&self, email: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(email.clone())
    }
    fn specialchars_decode(&self, text: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(text.clone())
    }
    fn sanitize_text_field(&self, text: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(text.clone())
    }
}

#[test]
fn new_methods_have_defaults() {
    let single = OldSites {
        multisite: false,
        blog: 1,
    };
    assert!(single.is_main_site().unwrap());
    assert!(!single.is_large_network_users().unwrap());
    let second = OldSites {
        multisite: true,
        blog: 2,
    };
    assert!(!second.is_main_site().unwrap());
    let main = OldSites {
        multisite: true,
        blog: 1,
    };
    assert!(main.is_main_site().unwrap());

    assert!(OldNotices.trigger_error("f", "m", 16384).is_ok());

    let array = PhpValue::Array(vec![(key("number"), PhpValue::Int(5))]);
    assert_eq!(OldFormatting.parse_args(&array).unwrap(), array);
    let object = PhpValue::Object {
        class: "stdClass".into(),
        properties: vec![(key("role"), PhpValue::Str(b"editor".to_vec()))],
    };
    assert_eq!(
        OldFormatting.parse_args(&object).unwrap(),
        PhpValue::Array(vec![(key("role"), PhpValue::Str(b"editor".to_vec()))])
    );
    assert_eq!(
        OldFormatting
            .parse_args(&PhpValue::Str(b"role=editor".to_vec()))
            .unwrap(),
        PhpValue::Array(Vec::new())
    );
}
