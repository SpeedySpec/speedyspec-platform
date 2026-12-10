//! The ports writing users reaches code this port doesn't own through. Each names the neutral answer an adapter
//! gives when its PHP target isn't declared.

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_hooks_contracts::HookValue;

use crate::UserError;

/// The password functions (pluggable.php): `wp_hash_password()`, `wp_generate_password()` and `wp_rand()`.
///
/// Neutral: `Err`. A write fails closed and never stores a plaintext or empty hash.
pub trait Passwords {
    /// `wp_hash_password( $password )`.
    fn hash(&self, password: &PhpValue) -> Result<PhpValue, UserError>;
    /// `wp_generate_password( $length, $special_chars )`.
    fn generate(&self, length: i64, special: bool) -> Result<PhpValue, UserError>;
    /// `wp_rand()`.
    fn rand(&self) -> Result<PhpValue, UserError>;

    /// `wp_check_password( $password, $hash, $user_id )` (pluggable.php L2854-L2898), which the sign-in callbacks
    /// call. Defaults to `false`, which fails closed.
    fn check(
        &self,
        password: &PhpValue,
        hash: &PhpValue,
        user_id: &PhpValue,
    ) -> Result<bool, UserError> {
        let _ = (password, hash, user_id);
        Ok(false)
    }

    /// `wp_password_needs_rehash( $hash, $user_id )` (pluggable.php L2922-L2956). Defaults to `false`.
    fn needs_rehash(&self, hash: &PhpValue, user_id: &PhpValue) -> Result<bool, UserError> {
        let _ = (hash, user_id);
        Ok(false)
    }
}

/// `wp_mail( $to, $subject, $message, $headers )` (pluggable.php).
///
/// Neutral: `false`.
pub trait Mailer {
    /// Sends one mail and answers `wp_mail()`'s value.
    fn mail(
        &self,
        to: &PhpValue,
        subject: &PhpValue,
        message: &PhpValue,
        headers: &PhpValue,
    ) -> Result<HookValue, UserError>;
}

/// `wp_delete_link( $link_id )` (wp-admin/includes/bookmark.php), as `wp_delete_user()` calls it.
///
/// Neutral: nothing.
pub trait Links {
    /// Deletes one link.
    fn delete_link(&self, id: &PhpValue) -> Result<(), UserError>;
}

/// What `wp_delete_user()` reads from a registered post type (wp-admin/includes/user.php L408-L418).
#[derive(Debug, Clone, PartialEq)]
pub struct UserPostTypeFacts {
    /// The type's name.
    pub name: Vec<u8>,
    /// `delete_with_user`, as the object holds it.
    pub delete_with_user: PhpValue,
    /// `post_type_supports( $name, 'author' )`.
    pub supports_author: bool,
}

/// The posts `wp_delete_user()` reaches (post.php).
///
/// Neutral: no types, nothing deleted.
pub trait UserPosts {
    /// `get_post_types( array(), 'objects' )`, in order.
    fn post_types(&self) -> Result<Vec<UserPostTypeFacts>, UserError>;
    /// `wp_delete_post( $post_id )`.
    fn delete_post(&self, id: &PhpValue) -> Result<(), UserError>;
}

/// The locale switching the change mails and registration read (l10n.php).
///
/// Neutral: `false`, nothing, `array()`.
pub trait Locales {
    /// `switch_to_user_locale( $user_id )`.
    fn switch_to_user_locale(&self, user_id: i64) -> Result<bool, UserError>;
    /// `restore_previous_locale()`.
    fn restore_previous_locale(&self) -> Result<(), UserError>;
    /// `get_available_languages()`.
    fn available_languages(&self) -> Result<PhpValue, UserError>;
}

/// The URLs the mails and notices print (link-template.php, general-template.php, functions.php).
///
/// Neutral: `''`; `nonce_url` answers the URL unchanged.
pub trait Urls {
    /// `home_url()`.
    fn home_url(&self) -> Result<PhpValue, UserError>;
    /// `self_admin_url( $path )`.
    fn self_admin_url(&self, path: &[u8]) -> Result<PhpValue, UserError>;
    /// `wp_login_url()`.
    fn login_url(&self) -> Result<PhpValue, UserError>;
    /// `wp_nonce_url( $url, $action )`.
    fn nonce_url(&self, url: &PhpValue, action: &[u8]) -> Result<PhpValue, UserError>;

    /// `wp_lostpassword_url()` (general-template.php L904-L931), which the sign-in errors link to. Defaults to `''`.
    fn lostpassword_url(&self) -> Result<PhpValue, UserError> {
        Ok(PhpValue::Str(Vec::new()))
    }

    /// `wp_login_url( $redirect, $force_reauth )` (general-template.php L687-L709), as `auth_redirect()` calls it.
    /// Defaults to `''`.
    fn login_url_for(
        &self,
        redirect: &PhpValue,
        force_reauth: bool,
    ) -> Result<PhpValue, UserError> {
        let _ = (redirect, force_reauth);
        Ok(PhpValue::Str(Vec::new()))
    }
}

/// `WP_Error` objects, made and read live, so `register_post` and `registration_errors` callbacks change the one
/// object `register_new_user()` answers.
///
/// No neutral answer: `WP_Error` is always declared in a worker.
pub trait ErrorObjects {
    /// `new WP_Error()`.
    fn new_error(&self) -> Result<HookValue, UserError>;
    /// `$error->add( $code, $message, $data )`.
    fn add(
        &self,
        error: &HookValue,
        code: &str,
        message: &PhpValue,
        data: &PhpValue,
    ) -> Result<(), UserError>;
    /// `$error->has_errors()`.
    fn has_errors(&self, error: &HookValue) -> Result<bool, UserError>;
    /// `is_wp_error( $value )`.
    fn is_error(&self, value: &HookValue) -> Result<bool, UserError>;

    /// `$error->get_error_code()` (class-wp-error.php): the first code, `''` when there is none, as
    /// `wp_authenticate()` reads it to decide on `wp_login_failed`. Defaults to `''`, an error
    /// with no code.
    fn error_code(&self, error: &HookValue) -> Result<PhpValue, UserError> {
        let _ = error;
        Ok(PhpValue::Str(Vec::new()))
    }
}

/// The request's superglobals and globals `register_new_user()` and `send_confirmation_on_profile_email()` read
/// and write.
pub trait RequestValues {
    /// `$_POST[ $key ]`, `None` when unset.
    fn post(&self, key: &str) -> Result<Option<PhpValue>, UserError>;
    /// `$_POST[ $key ] = $value`.
    fn set_post(&self, key: &str, value: &PhpValue) -> Result<(), UserError>;
    /// `$_COOKIE[ $key ]`, `None` when unset.
    fn cookie(&self, key: &str) -> Result<Option<PhpValue>, UserError>;
    /// `$GLOBALS[ $name ]`, `null` when unset.
    fn global(&self, name: &str) -> Result<HookValue, UserError>;
    /// `$GLOBALS[ $name ] = $value`.
    fn set_global(&self, name: &str, value: &HookValue) -> Result<(), UserError>;

    /// `$_SERVER[ $name ]`, `None` when unset, as `wp_validate_auth_cookie()` reads `REQUEST_METHOD` and
    /// `auth_redirect()` reads `REQUEST_URI` and `HTTP_HOST` (pluggable.php L788-L1356). Defaults to `None`.
    fn server(&self, name: &str) -> Result<Option<PhpValue>, UserError> {
        let _ = name;
        Ok(None)
    }

    /// `is_ssl()` (load.php L1699-L1713). Defaults to `false`.
    fn is_ssl(&self) -> Result<bool, UserError> {
        Ok(false)
    }

    /// `$_REQUEST[ $key ]`, as `check_admin_referer()` and `check_ajax_referer()` read the nonce (pluggable.php)
    /// L1380-L1464). Defaults to `None`, unset.
    fn request(&self, key: &str) -> Result<Option<PhpValue>, UserError> {
        let _ = key;
        Ok(None)
    }

    /// `is_blog_admin()` (load.php): whether this request is a site's admin screen, as
    /// `wp_validate_logged_in_cookie()` reads it. Defaults to `false`, not an admin screen.
    fn is_blog_admin(&self) -> Result<bool, UserError> {
        Ok(false)
    }

    /// `is_network_admin()` (load.php): whether this request is the network admin. Defaults to `false`.
    fn is_network_admin(&self) -> Result<bool, UserError> {
        Ok(false)
    }
}

/// `wp_admin_notice( $message, $args )` (wp-admin/includes/misc.php).
///
/// Neutral: nothing printed.
pub trait AdminNotices {
    /// Prints one notice.
    fn admin_notice(&self, message: &PhpValue, args: &PhpValue) -> Result<(), UserError>;
}

/// `register_meta( $object_type, $meta_key, $args )` (meta.php).
///
/// Neutral: `false`.
pub trait MetaRegistration {
    /// Registers one meta key and answers `register_meta()`'s value.
    fn register_meta(
        &self,
        object_type: &str,
        key: &[u8],
        args: &PhpValue,
    ) -> Result<HookValue, UserError>;
}

/// The auth cookie refresh `wp_update_user()` runs when the current user's password changes (user.php
/// L2979-L3001), over pluggable.php's functions.
///
/// Neutral: `false`, nothing, nothing.
pub trait AuthCookieRefresh {
    /// `wp_parse_auth_cookie( '', 'logged_in' )`.
    fn logged_in_cookie(&self) -> Result<PhpValue, UserError>;
    /// `wp_clear_auth_cookie()`.
    fn clear(&self) -> Result<(), UserError>;
    /// `wp_set_auth_cookie( $user_id, $remember, '', $token )`.
    fn set(&self, user_id: i64, remember: bool, token: &PhpValue) -> Result<(), UserError>;
}

/// pluggable.php's `wp_new_user_notification( $user_id, null, $notify )`, as `wp_send_new_user_notifications()`
/// calls it.
///
/// Neutral: nothing.
pub trait NewUserNotification {
    /// Sends the new user's notifications.
    fn notify(&self, user_id: &PhpValue, notify: &PhpValue) -> Result<(), UserError>;
}
