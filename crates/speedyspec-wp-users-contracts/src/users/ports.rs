//! The ports reading users reaches code that is not ported yet through.

use speedyspec_php_serialize::{PhpKey, PhpValue};

use crate::UserError;

/// formatting.php's sanitizers and escapers `get_data_by()` and `sanitize_user_field()` call, filters included.
pub trait Formatting {
    /// `sanitize_user( $name, $strict )`.
    fn sanitize_user(&self, name: &PhpValue, strict: bool) -> Result<PhpValue, UserError>;
    /// `esc_html( $text )`.
    fn esc_html(&self, text: &PhpValue) -> Result<PhpValue, UserError>;
    /// `esc_attr( $text )`.
    fn esc_attr(&self, text: &PhpValue) -> Result<PhpValue, UserError>;
    /// `esc_url( $url )`.
    fn esc_url(&self, url: &PhpValue) -> Result<PhpValue, UserError>;
    /// `esc_js( $text )`.
    fn esc_js(&self, text: &PhpValue) -> Result<PhpValue, UserError>;
    /// `sanitize_title( $title )`, as `wp_insert_user()` makes a nicename (user.php L2372).
    fn sanitize_title(&self, title: &PhpValue) -> Result<PhpValue, UserError>;
    /// `is_email( $email )`, as the writes and registration check an email.
    fn is_email(&self, email: &PhpValue) -> Result<PhpValue, UserError>;
    /// `wp_specialchars_decode( $text, ENT_QUOTES )`, as the change mails decode the site name.
    fn specialchars_decode(&self, text: &PhpValue) -> Result<PhpValue, UserError>;
    /// `sanitize_text_field( $text )`, as `send_confirmation_on_profile_email()` reads `$_POST['email']`.
    fn sanitize_text_field(&self, text: &PhpValue) -> Result<PhpValue, UserError>;

    /// `wp_parse_args( $args )` with no defaults (functions.php), as `WP_User_Query::fill_query_vars()` and
    /// `prepare_query()` call it (class-wp-user-query.php L126, L275). Defaults to an array as it is, an object's
    /// properties, and `array()` for anything else; a PHP adapter runs WordPress's, `wp_parse_str()` and its filter
    /// included.
    fn parse_args(&self, args: &PhpValue) -> Result<PhpValue, UserError> {
        Ok(match args {
            PhpValue::Array(_) => args.clone(),
            PhpValue::Object { properties, .. } => PhpValue::Array(
                properties
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect::<Vec<(PhpKey, PhpValue)>>(),
            ),
            _ => PhpValue::Array(Vec::new()),
        })
    }
}

/// The clock `wp_cache_set_last_changed()` reads.
pub trait Microtime {
    /// PHP's `microtime()` with no argument: `"0.12345600 1700000000"`.
    fn microtime(&self) -> Result<Vec<u8>, UserError>;
}

/// The caches `remove_user_from_blog()` cleans after moving a user's posts and links (user.php L296-L310).
pub trait CacheCleaners {
    /// `clean_post_cache( $id )`.
    fn clean_post_cache(&self, id: i64) -> Result<(), UserError>;
    /// `clean_bookmark_cache( $id )`.
    fn clean_bookmark_cache(&self, id: i64) -> Result<(), UserError>;
}

/// What `get_blogs_of_user()` reads from a `WP_Site` (user.php L1139-L1152), each field as the object holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct SiteFacts {
    /// `userblog_id`, the site's id.
    pub id: i64,
    /// `domain`.
    pub domain: PhpValue,
    /// `path`.
    pub path: PhpValue,
    /// `site_id`, the network's id.
    pub network_id: PhpValue,
    /// `blogname`.
    pub blogname: PhpValue,
    /// `siteurl`.
    pub siteurl: PhpValue,
    /// `archived`.
    pub archived: PhpValue,
    /// `mature`.
    pub mature: PhpValue,
    /// `spam`.
    pub spam: PhpValue,
    /// `deleted`.
    pub deleted: PhpValue,
}
