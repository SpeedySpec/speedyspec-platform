//! The ports `map_meta_cap()`, the role store and the super admins read code that is not ported yet through.
//!
//! Each answers only the facts the rules use. During a PHP request the implementations' PHP adapters call
//! WordPress's functions (native where ported), so a plugin's change to a live object (`$post_type->cap`, a term
//! from `get_term()`) is what the rules see.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{SiteFacts, UserError};

/// The post fields `map_meta_cap()` reads from `get_post()`.
#[derive(Debug, Clone, PartialEq)]
pub struct PostFacts {
    /// `ID`.
    pub id: i64,
    /// `post_type`.
    pub post_type: Vec<u8>,
    /// `post_author`, as the object holds it (WordPress compares `(int)` and checks truthiness).
    pub post_author: PhpValue,
    /// `post_status`.
    pub post_status: Vec<u8>,
    /// `post_parent`, as the object holds it.
    pub post_parent: PhpValue,
}

/// The fields `map_meta_cap()` reads from a post status object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusFacts {
    /// `public`, truthy.
    pub public: bool,
    /// `private`, truthy.
    pub private: bool,
}

/// The fields `map_meta_cap()` reads from a post type object.
#[derive(Debug, Clone, PartialEq)]
pub struct PostTypeFacts {
    /// `map_meta_cap`, truthy.
    pub map_meta_cap: bool,
    /// `get_object_vars( $post_type->cap )`; a capability the object lacks reads as `null`.
    pub cap: Vec<(PhpKey, PhpValue)>,
}

/// The fields `map_meta_cap()` reads from `get_term()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermFacts {
    /// `term_id`.
    pub term_id: i64,
    /// `taxonomy`.
    pub taxonomy: Vec<u8>,
}

/// What `edit_block_binding` reads from a `WP_Block_Editor_Context`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlockContextFacts {
    /// `$context->post->ID`, when `isset( $context->post )`.
    pub post_id: Option<PhpValue>,
    /// `$context->name`, when `isset( $context->name )`.
    pub name: Option<PhpValue>,
}

/// Posts, post types and post statuses, for `map_meta_cap()`'s post rules (capabilities.php L81-L423, L808-L836).
pub trait CapabilityPosts {
    /// `get_post( $post )`, or `None` when it is falsy. `post` is what the caller passed: an id, a numeric string or
    /// a `WP_Post` object (`current_user_can( 'edit_post', $post )`).
    fn post(&self, post: &HookValue) -> Result<Option<PostFacts>, UserError>;
    /// What `edit_block_binding` reads from its block editor context (L809-L818): `$context->post->ID` when
    /// `isset( $context->post )`, and `$context->name` when `isset( $context->name )`. Anything that isn't an object
    /// has neither.
    fn block_editor_context(&self, context: &HookValue) -> Result<BlockContextFacts, UserError>;
    /// `get_post_status( $post )`, or `None` when it is `false`. `post` is what the rule's `get_post()` was given
    /// (an id or a `WP_Post`), so an object that isn't the stored row (unsaved, changed in memory, from another site)
    /// is answered from the object itself, as WordPress does.
    fn post_status(&self, post: &HookValue) -> Result<Option<Vec<u8>>, UserError>;
    /// `get_post_status_object( $name )`, or `None`.
    fn status_object(&self, name: &[u8]) -> Result<Option<StatusFacts>, UserError>;
    /// `get_post_type_object( $name )`, or `None`.
    fn post_type(&self, name: &[u8]) -> Result<Option<PostTypeFacts>, UserError>;
    /// `get_post_meta( $id, '_wp_trash_meta_status', true )`.
    fn trash_meta_status(&self, id: i64) -> Result<PhpValue, UserError>;
    /// `edit_block_binding`'s step (L831-L835): `$post_type_object->capabilities ??= array()` on the live object,
    /// then `get_post_type_capabilities( $post_type_object )->edit_post`.
    fn edit_post_cap_for_block_binding(&self, post_type: &[u8]) -> Result<PhpValue, UserError>;
    /// `$post_type_meta_caps[ $cap ]`, or `None` when it isn't set (L839-L842).
    fn meta_cap_alias(&self, cap: &PhpValue) -> Result<Option<PhpValue>, UserError>;
}

/// Terms and taxonomies, for `map_meta_cap()`'s term rules (L708-L750).
pub trait CapabilityTerms {
    /// `get_term( $id )`, or `None` for a falsy term or a `WP_Error`.
    fn term(&self, id: i64) -> Result<Option<TermFacts>, UserError>;
    /// `get_taxonomy( $taxonomy )->cap->$name`, or `None` when there's no such taxonomy.
    fn taxonomy_cap(&self, taxonomy: &[u8], name: &[u8]) -> Result<Option<PhpValue>, UserError>;
}

/// Comments, for `edit_comment` (L554-L586).
pub trait Comments {
    /// `get_comment( $id )->comment_post_ID`, or `None` when there's no comment.
    fn comment_post_id(&self, id: &HookValue) -> Result<Option<PhpValue>, UserError>;
}

/// Object meta, for the meta capabilities (L424-L553).
pub trait ObjectMeta {
    /// `get_object_subtype( $object_type, $id )`.
    fn subtype(&self, object_type: &str, id: i64) -> Result<Vec<u8>, UserError>;
    /// `is_protected_meta( $key, $object_type )`.
    fn is_protected(&self, key: &PhpValue, object_type: &str) -> Result<bool, UserError>;
}

/// `wp_is_file_mod_allowed()` (load.php).
pub trait FileMods {
    /// `wp_is_file_mod_allowed( $context )`.
    fn allowed(&self, context: &str) -> Result<bool, UserError>;
}

/// Constants from `wp-config.php`.
pub trait Constants {
    /// `defined( $name ) && constant( $name )` is truthy.
    fn is_true(&self, name: &str) -> Result<bool, UserError>;

    /// `defined( $name )`, whatever its value (`MULTISITE` in `get_blogs_of_user()`, user.php L1110). Defaults to
    /// `false`.
    fn is_defined(&self, name: &str) -> Result<bool, UserError> {
        let _ = name;
        Ok(false)
    }

    /// `constant( $name )` when it is defined, as `wp_salt()` reads `AUTH_KEY` and its siblings (pluggable.php)
    /// L2594-L2707). Defaults to `None`, nothing defined.
    fn value(&self, name: &str) -> Result<Option<PhpValue>, UserError> {
        let _ = name;
        Ok(None)
    }

    /// `define( $name, $value )` when `! defined( $name )`, as `wp_cookie_constants()` and `ms_cookie_constants()`
    /// define the cookie constants (default-constants.php L243-L341, ms-default-constants.php L52-L91): `true` when
    /// it defined the constant, `false` when it was already defined. Defaults to `false`, nothing defined.
    fn define(&self, name: &str, value: &PhpValue) -> Result<bool, UserError> {
        let _ = (name, value);
        Ok(false)
    }
}

/// The site and network, for multisite.
pub trait Sites {
    /// `is_multisite()`.
    fn is_multisite(&self) -> Result<bool, UserError>;
    /// `get_current_blog_id()`.
    fn current_blog_id(&self) -> Result<u64, UserError>;
    /// `$wpdb->get_blog_prefix( $site )`.
    fn blog_prefix(&self, site: u64) -> Result<Vec<u8>, UserError>;
    /// `get_blog_option( $site, $name, $default )`.
    fn blog_option(
        &self,
        site: u64,
        name: &[u8],
        default: &PhpValue,
    ) -> Result<PhpValue, UserError>;
    /// `update_blog_option( $site, $name, $value )`.
    fn update_blog_option(
        &self,
        site: u64,
        name: &[u8],
        value: &PhpValue,
    ) -> Result<bool, UserError>;

    /// `$wpdb->base_prefix`, the prefix of the network's tables and of every site's user meta keys. Defaults to
    /// `blog_prefix( 1 )`, which equals it.
    fn base_prefix(&self) -> Result<Vec<u8>, UserError> {
        self.blog_prefix(1)
    }

    /// `is_user_spammy( $user )` (ms-functions.php) for a `WP_User`: its network `spam` flag, as
    /// `wp_authenticate_spam_check()` reads it on multisite. Defaults to `false`, as on a single
    /// site, where no user is flagged.
    fn is_user_spammy(&self, user: &HookValue) -> Result<bool, UserError> {
        let _ = user;
        Ok(false)
    }

    /// `switch_to_blog( $site )`: `true` when it switched. Defaults to `false`, no switch.
    ///
    /// `site` is the caller's value as it is, never turned into an int: WordPress compares it with the current site
    /// using `===`, so the string `'3'` on site 3 switches in full (`$GLOBALS['blog_id']`, the object cache and
    /// `switch_blog` all see `'3'`), and a junk value such as `'abc'` switches to the base prefix rather than staying.
    fn switch_to_blog(&self, site: &PhpValue) -> Result<bool, UserError> {
        let _ = site;
        Ok(false)
    }

    /// `restore_current_blog()`: `true` when it restored. Defaults to `false`.
    fn restore_current_blog(&self) -> Result<bool, UserError> {
        Ok(false)
    }

    /// `get_site( $id )`'s facts, or `None` when there's no such site. Defaults to `None`.
    fn site(&self, id: i64) -> Result<Option<SiteFacts>, UserError> {
        let _ = id;
        Ok(None)
    }

    /// `get_sites()` with `get_blogs_of_user()`'s arguments (user.php L1127-L1135): `site__in` set to `ids`,
    /// `number` set to the count, `update_site_meta_cache` false, and, unless `all`, only sites that aren't archived,
    /// spam or deleted. Defaults to none.
    fn sites(&self, ids: &[i64], all: bool) -> Result<Vec<SiteFacts>, UserError> {
        let _ = (ids, all);
        Ok(Vec::new())
    }

    /// `is_main_site()` with no arguments (functions.php): `true` on a single site, else whether the current site is
    /// the main one. Defaults to `!is_multisite() || current_blog_id() == 1`.
    fn is_main_site(&self) -> Result<bool, UserError> {
        Ok(!self.is_multisite()? || self.current_blog_id()? == 1)
    }

    /// `wp_is_large_network( 'users' )` (ms-functions.php), as `WP_User_Query::prepare_query()` asks it on multisite
    /// (class-wp-user-query.php L722). Defaults to `false`.
    fn is_large_network_users(&self) -> Result<bool, UserError> {
        Ok(false)
    }

    /// `get_current_network_id()` (load.php L1534-L1546), which `wp_salt()` reads on multisite (pluggable.php)
    /// L2594-L2707). Defaults to `1`, the one network of a single site.
    fn current_network_id(&self) -> Result<u64, UserError> {
        Ok(1)
    }

    /// `get_network()` with no argument (ms-network.php L23-L51): the current network's facts, which
    /// `ms_cookie_constants()` reads. Defaults to `None`, no network.
    fn network(&self) -> Result<Option<Network>, UserError> {
        Ok(None)
    }

    /// `is_subdomain_install()` (ms-load.php L18-L24). Defaults to `false`.
    fn is_subdomain_install(&self) -> Result<bool, UserError> {
        Ok(false)
    }
}

/// What `ms_cookie_constants()` reads from `get_network()`'s `WP_Network` (ms-default-constants.php L52-L91).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Network {
    /// `$network->path`.
    pub path: String,
    /// `$network->domain`.
    pub domain: String,
    /// `$network->cookie_domain`.
    pub cookie_domain: String,
}

/// The users themselves, until the users port reads them natively.
pub trait UserLookup {
    /// The login of `wp_get_current_user()` for a falsy `user`, else of `get_userdata( $user )`; `None` unless the
    /// user `exists()`.
    fn user_login(&self, user: &PhpValue) -> Result<Option<Vec<u8>>, UserError>;
    /// That user object's `has_cap( $cap )`; `false` when there's no user.
    fn has_cap(&self, user: &PhpValue, cap: &[u8]) -> Result<bool, UserError>;
    /// `user_can( $user_id, $cap )`.
    fn user_can(&self, user_id: &PhpValue, cap: &[u8]) -> Result<bool, UserError>;

    /// `get_current_user_id()`. Defaults to `0`, nobody.
    fn current_user_id(&self) -> Result<i64, UserError> {
        Ok(0)
    }

    /// `wp_get_current_user()`. Defaults to `null`.
    fn current_user(&self) -> Result<HookValue, UserError> {
        Ok(HookValue::Null)
    }
}

/// `__()` and `_x()` in the `default` domain.
pub trait Translator {
    /// The translation of `text`, or `text`.
    fn translate(&self, text: &str, context: Option<&str>) -> Result<String, UserError>;
}

/// WordPress's developer notices.
pub trait Notices {
    /// `_doing_it_wrong( $function, $message, $version )`.
    fn doing_it_wrong(&self, function: &str, message: &str, version: &str)
    -> Result<(), UserError>;
    /// `_deprecated_function( $function, $version, $replacement )`.
    fn deprecated_function(
        &self,
        function: &str,
        version: &str,
        replacement: &str,
    ) -> Result<(), UserError>;
    /// `_deprecated_hook( $hook, $version, $replacement )`. The hooks contract has no `apply_filters_deprecated()`, so
    /// callers build it from WordPress's body: the value unchanged without callbacks; otherwise this notice, then
    /// the filter.
    fn deprecated_hook(
        &self,
        hook: &str,
        version: &str,
        replacement: &str,
    ) -> Result<(), UserError>;

    /// `_deprecated_argument( $function, $version, $message )`. Defaults to raising nothing.
    fn deprecated_argument(
        &self,
        function: &str,
        version: &str,
        message: &str,
    ) -> Result<(), UserError> {
        let _ = (function, version, message);
        Ok(())
    }

    /// `wp_trigger_error( $function, $message, $error_level )` (functions.php), as `WP_User_Query`'s magic methods
    /// raise it with `E_USER_DEPRECATED` (class-wp-user-query.php L1141-L1214). Defaults to raising nothing.
    fn trigger_error(&self, function: &str, message: &str, level: i64) -> Result<(), UserError> {
        let _ = (function, message, level);
        Ok(())
    }
}
