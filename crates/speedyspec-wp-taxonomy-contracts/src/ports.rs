//! The ports the taxonomy implementations call out through, to code that is not ported yet or belongs to another
//! seam. Each has a PHP adapter that calls WordPress's function when it is declared and gives a neutral answer
//! otherwise.

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::TaxonomyError;

/// `__()` and `_x()` in the `default` text domain: the default labels (class-wp-taxonomy.php L601-L650) and
/// `get_taxonomy_labels()`' template name (taxonomy.php L740). Neutral: WordPress's English.
pub trait Translator {
    /// The translation of `text`, in `context` when given (`_x()`).
    fn translate(&self, text: &str, context: Option<&str>) -> String;
}

/// The formatting and argument functions the registry uses (formatting.php, functions.php).
pub trait Formatting {
    /// `wp_parse_args( $value )` with no defaults: an array as it is, an object's `get_object_vars()`, anything
    /// else as PHP's `parse_str()` reads its string (`true` is `"1"`, so `array( 1 => '' )`). `set_props()` parses
    /// its args and a `rewrite` that is not `false` through it (class-wp-taxonomy.php L313, L393).
    fn parse_args(&self, value: &PhpValue) -> Result<Vec<(PhpKey, PhpValue)>, TaxonomyError>;

    /// `sanitize_title_with_dashes( $title )`, for a string `query_var` and the default rewrite slug
    /// (class-wp-taxonomy.php L381-L404). Bytes in, bytes out.
    fn sanitize_title_with_dashes(&self, title: &[u8]) -> Vec<u8>;

    /// `sanitize_title( $title )`, with its `sanitize_title` filter, for the default term's slug
    /// (taxonomy.php L559).
    fn sanitize_title(&self, title: &[u8]) -> Result<Vec<u8>, TaxonomyError>;
}

/// The notice channel: `_doing_it_wrong()`, which `register_taxonomy()` calls for a bad name (taxonomy.php L538).
pub trait Notices {
    /// `_doing_it_wrong( $function, $message, $version )`.
    fn doing_it_wrong(&self, function: &str, message: &str, version: &str);
}

/// What `set_props()` and `add_rewrite_rules()` ask about the request (class-wp-taxonomy.php L381, L392, L505).
pub trait RequestContext {
    /// `is_admin()`.
    fn is_admin(&self) -> bool;
}

/// The rewrite and query-var calls `WP_Taxonomy::add_rewrite_rules()` and `remove_rewrite_rules()` make
/// (class-wp-taxonomy.php L496-L538), and `$wp_rewrite->using_index_permalinks()` for
/// `create_initial_taxonomies()` (taxonomy.php L50).
pub trait Rewrite {
    /// `if ( $wp ) $wp->add_query_var( $qv )`: nothing when there is no `$wp`.
    fn add_query_var(&self, query_var: &PhpValue) -> Result<(), TaxonomyError>;

    /// `$wp->remove_query_var( $qv )`, called as WordPress calls it: with no `$wp` it is PHP's `Error`
    /// (`Call to a member function remove_query_var() on null`), as [`TaxonomyError::Thrown`].
    fn remove_query_var(&self, query_var: &PhpValue) -> Result<(), TaxonomyError>;

    /// `add_rewrite_tag( $tag, $regex, $query )`.
    fn add_rewrite_tag(&self, tag: &[u8], regex: &[u8], query: &[u8]) -> Result<(), TaxonomyError>;

    /// `add_permastruct( $name, $struct, $args )`.
    fn add_permastruct(
        &self,
        name: &[u8],
        structure: &[u8],
        args: &PhpValue,
    ) -> Result<(), TaxonomyError>;

    /// `remove_rewrite_tag( $tag )`.
    fn remove_rewrite_tag(&self, tag: &[u8]) -> Result<(), TaxonomyError>;

    /// `remove_permastruct( $name )`.
    fn remove_permastruct(&self, name: &[u8]) -> Result<(), TaxonomyError>;

    /// `$wp_rewrite->using_index_permalinks()`.
    fn using_index_permalinks(&self) -> Result<bool, TaxonomyError>;
}

/// `WP_Taxonomy::get_rest_controller()`'s steps after its `show_in_rest` check and its class choice
/// (class-wp-taxonomy.php L568-L592): `class_exists()`, `is_subclass_of( $class, WP_REST_Controller::class )`,
/// creating the controller once into `$taxonomy->rest_controller`, and the `instanceof` check. Neutral: `null`.
pub trait RestControllers {
    /// The controller `$taxonomy` (the live `WP_Taxonomy` object) answers for `class`, or `null` where WordPress
    /// returns `null`.
    fn controller(&self, taxonomy: &HookValue, class: &[u8]) -> Result<HookValue, TaxonomyError>;
}

/// `current_theme_supports()` (theme.php), for `create_initial_taxonomies()`' `post_format` (taxonomy.php L184).
/// Neutral: `false`.
pub trait ThemeSupports {
    /// `current_theme_supports( $feature )`.
    fn current_theme_supports(&self, feature: &str) -> Result<bool, TaxonomyError>;
}

/// `register_taxonomy()`'s default-term step (taxonomy.php L550-L569), over the term functions later phases port.
/// Neutral: no term, so no `default_term_{$taxonomy}` option is written.
pub trait DefaultTerms {
    /// `term_exists( $name, $taxonomy )`'s `term_id`, `None` when the answer is falsy.
    fn term_exists(
        &self,
        name: &PhpValue,
        taxonomy: &[u8],
    ) -> Result<Option<PhpValue>, TaxonomyError>;

    /// `wp_insert_term( $name, $taxonomy, array( 'slug' => $slug, 'description' => $description ) )`'s `term_id`,
    /// `None` for a `WP_Error`.
    fn insert_term(
        &self,
        name: &PhpValue,
        taxonomy: &[u8],
        slug: &[u8],
        description: &PhpValue,
    ) -> Result<Option<PhpValue>, TaxonomyError>;
}

/// `get_attachment_taxonomies()` (media.php), which `get_object_taxonomies()` answers for an attachment post
/// (taxonomy.php L321). Neutral: `array()`.
pub trait Attachments {
    /// `get_attachment_taxonomies( $attachment, $output )`, live values (the objects of `'objects'`).
    fn attachment_taxonomies(
        &self,
        attachment: &HookValue,
        output: &PhpValue,
    ) -> Result<HookValue, TaxonomyError>;
}
