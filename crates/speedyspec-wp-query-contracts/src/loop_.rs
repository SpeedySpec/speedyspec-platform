//! `WP_Query`'s loop, postdata and conditionals (class-wp-query.php, WordPress 7.2-RC2) over a [`QueryState`].

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use crate::{QueryError, QueryState};

/// The nine elements `generate_postdata()` gives (class-wp-query.php L5039, `compact( 'id', 'authordata', … )`),
/// in its key order.
///
/// A plain value. Where `generate_postdata()` returns `false` (no post), the caller holds `None` instead of a
/// `PostData`. `setup_postdata()` writes each field to the PHP global of the same name.
#[derive(Clone, Debug, PartialEq)]
pub struct PostData {
    /// `$id`: `(int) $post->ID` (L4959).
    pub id: i64,
    /// `$authordata`: `get_userdata( $post->post_author )` as it answered (a `WP_User`, or `false`) (L4961).
    pub authordata: PhpValue,
    /// `$currentday`: `sprintf( '%s.%s.%s', $day, $currentmonth, $year )` from `post_date`'s bytes (`'30.11.26'`),
    /// or `false` for an empty date or `0000-00-00 00:00:00` (L4963–4974).
    pub currentday: PhpValue,
    /// `$currentmonth`: `substr( $post_date, 5, 2 )`, or `false` with `currentday` (L4969).
    pub currentmonth: PhpValue,
    /// `$page`: `$this->get( 'page' )` as it answered, or the int `1` where that is falsy (L4978–4981).
    pub page: PhpValue,
    /// `$pages`: the content split on `<!--nextpage-->`, through the `content_pagination` filter, as it answered
    /// (L4995–5026).
    pub pages: PhpValue,
    /// `$multipage`: `1` where there is more than one page, else `0` (L5030–5037).
    pub multipage: i64,
    /// `$more`: `1` on the post's own permalink, on a feed, or past page 1 of a paged post, else `0`
    /// (L4987–4993, L5031–5033).
    pub more: i64,
    /// `$numpages`: `count( $pages )` (L5028).
    pub numpages: i64,
}

impl PostData {
    /// The `compact()` names, in RC2's order (L5039).
    pub const KEYS: [&'static str; 9] = [
        "id",
        "authordata",
        "currentday",
        "currentmonth",
        "page",
        "pages",
        "multipage",
        "more",
        "numpages",
    ];

    /// `compact( 'id', … )`: the array `generate_postdata()` returns, keyed by [`PostData::KEYS`] in order.
    pub fn compact(&self) -> PhpValue {
        let values = [
            PhpValue::Int(self.id),
            self.authordata.clone(),
            self.currentday.clone(),
            self.currentmonth.clone(),
            self.page.clone(),
            self.pages.clone(),
            PhpValue::Int(self.multipage),
            PhpValue::Int(self.more),
            PhpValue::Int(self.numpages),
        ];
        PhpValue::Array(
            Self::KEYS
                .iter()
                .zip(values)
                .map(|(name, value)| (PhpKey::Str(name.as_bytes().to_vec()), value))
                .collect(),
        )
    }
}

/// `WP_Query`'s loop and postdata methods over a [`QueryState`].
///
/// `owner` is `$this` where WordPress passes it to a hook or calls a method on it: the `loop_start`, `loop_end`,
/// `loop_no_results` and `the_post` actions, and `$this->rewind_posts()`, `$this->setup_postdata()`,
/// `$this->generate_postdata()`, `$this->get()`, `$this->is_page()`, `$this->is_single()` and `$this->is_feed()`. A
/// Rust-only caller passes the hooks contract's null value.
///
/// The comment loop's methods take no `owner`: no hook is given `$this`. Where RC2 calls `$this->next_comment()`
/// or `$this->rewind_comments()`, a subclass's override runs through the implementation's own `$this` dispatch (the
/// server's `QueryThis`), not through this trait.
///
/// The PHP globals the methods read and write (`$post`, `$id`, `$authordata`, `$currentday`, `$currentmonth`,
/// `$page`, `$pages`, `$multipage`, `$more`, `$numpages`, `$comment`, and `$wp_query` for the global
/// `get_queried_object_id()`) go through the [`Globals`](crate::Globals) port. Every method is fallible: each can
/// fire a hook or reach a PHP adapter, and a PHP `TypeError` or other `Error` travels as [`QueryError::Type`] or
/// [`QueryError::Thrown`].
pub trait QueryLoop {
    /// `next_post()` (L3774): `++$this->current_post`, then `$this->post = $this->posts[ $this->current_post ]`, and
    /// that post. Past the end the offset is undefined, so the post is null (PHP warns).
    fn next_post(&self, state: &mut QueryState) -> Result<PhpValue, QueryError>;

    /// `the_post()` (L3793). Outside the loop, it primes the caches by `fields` (`_prime_post_caches()` and
    /// `get_post()` for `ids` and partial rows) and calls `update_post_author_caches()`. It sets `in_the_loop` and
    /// clears `before_loop`, fires `loop_start` with `owner` at `current_post === -1`, sets the global `$post` to
    /// `next_post()`'s answer (a full post for `ids` and partial rows), then `setup_postdata()`.
    fn the_post(&self, state: &mut QueryState, owner: &HookValue) -> Result<(), QueryError>;

    /// `have_posts()` (L3871): `true` while `current_post + 1 < post_count`. At the last post (strictly
    /// `current_post + 1 === post_count`, and `post_count > 0`), it fires `loop_end` with `owner` and calls
    /// `rewind_posts()`. With `post_count === 0`, it clears `before_loop` and fires `loop_no_results` with `owner`.
    /// In each of these cases `in_the_loop` ends `false` and the answer is `false`.
    fn have_posts(&self, state: &mut QueryState, owner: &HookValue) -> Result<bool, QueryError>;

    /// `rewind_posts()` (L3908): `current_post` back to `-1`, and `post` to `posts[0]` where `post_count > 0`.
    fn rewind_posts(&self, state: &mut QueryState) -> Result<(), QueryError>;

    /// `next_comment()` (L3922): `++$this->current_comment`, then `$this->comment = $this->comments[ … ]`, and that
    /// comment (null past the end).
    fn next_comment(&self, state: &mut QueryState) -> Result<PhpValue, QueryError>;

    /// `the_comment()` (L3937): the global `$comment` to `next_comment()`'s answer, then the `comment_loop_start`
    /// action (no arguments) at `current_comment === 0`.
    fn the_comment(&self, state: &mut QueryState) -> Result<(), QueryError>;

    /// `have_comments()` (L3963): `true` while `current_comment + 1 < comment_count`; at the end (strictly
    /// `current_comment + 1 === comment_count`) it calls `rewind_comments()`; then `false`.
    fn have_comments(&self, state: &mut QueryState) -> Result<bool, QueryError>;

    /// `rewind_comments()` (L3978): `current_comment` back to `-1`, and `comment` to `comments[0]` where
    /// `comment_count > 0`.
    fn rewind_comments(&self, state: &mut QueryState) -> Result<(), QueryError>;

    /// `setup_postdata( $post )` (L4901): `get_post( $post )` unless it is a `WP_Post`, `false` for no post or where
    /// `generate_postdata()` gives `false`. Otherwise it writes the nine [`PostData`] globals, fires the `the_post`
    /// action with the post and `owner`, and answers `true`.
    fn setup_postdata(
        &self,
        state: &mut QueryState,
        owner: &HookValue,
        post: &PhpValue,
    ) -> Result<bool, QueryError>;

    /// `generate_postdata( $post )` (L4949): `get_post( $post )` unless it is a `WP_Post`; `None` where WordPress
    /// returns `false` (no post). `more` compares the *global* `get_queried_object_id()` (on `$wp_query`, not
    /// `$this`) with `$post->ID`. `pages` passes the `content_pagination` filter, and a non-array answer is
    /// `count()`'s PHP `TypeError`.
    fn generate_postdata(
        &self,
        state: &mut QueryState,
        owner: &HookValue,
        post: &PhpValue,
    ) -> Result<Option<PostData>, QueryError>;

    /// `reset_postdata()` (L5155): where `! empty( $this->post )`, the global `$post` to `$this->post`, then
    /// `setup_postdata( $this->post )`; otherwise nothing.
    fn reset_postdata(&self, state: &mut QueryState, owner: &HookValue) -> Result<(), QueryError>;
}

/// `WP_Query`'s `is_*()` methods that take arguments or read options (L4217–4810). The 18 that only read a flag
/// keep WordPress's own one-line bodies, so they are not here.
///
/// The argument matches follow RC2: `array_map( 'strval', (array) $x )` then a strict `in_array()` against the
/// queried object's id, title and name (or term id, name and slug). Each method may compute the queried object
/// (`get_queried_object()`, which writes `queried_object` and `queried_object_id`), so it takes the state mutably.
/// Where RC2 calls `$this->is_home()` or `$this->is_page()`, an implementation runs a subclass's override. Every
/// method is fallible.
pub trait QueryConditionals {
    /// `is_post_type_archive( $post_types )` (L4217): the flag's truth when `post_types` is empty or the flag is
    /// off. Otherwise the `post_type` var (its first entry for an array) through `get_post_type_object()`, and its
    /// `name` strictly in `(array) $post_types`.
    fn is_post_type_archive(
        &self,
        state: &mut QueryState,
        post_types: &PhpValue,
    ) -> Result<bool, QueryError>;

    /// `is_attachment( $attachment )` (L4244): the queried post's `ID`, `post_title` or `post_name`.
    fn is_attachment(
        &self,
        state: &mut QueryState,
        attachment: &PhpValue,
    ) -> Result<bool, QueryError>;

    /// `is_author( $author )` (L4282): the queried user's `ID`, `nickname` or `user_nicename`.
    fn is_author(&self, state: &mut QueryState, author: &PhpValue) -> Result<bool, QueryError>;

    /// `is_category( $category )` (L4321): the queried term's `term_id`, `name` or `slug`.
    fn is_category(&self, state: &mut QueryState, category: &PhpValue) -> Result<bool, QueryError>;

    /// `is_tag( $tag )` (L4360): the queried term's `term_id`, `name` or `slug`.
    fn is_tag(&self, state: &mut QueryState, tag: &PhpValue) -> Result<bool, QueryError>;

    /// `is_tax( $taxonomy, $term )` (L4409). The queried object's `taxonomy` must be strictly in `array_intersect(
    /// array_keys( $wp_taxonomies ), (array) $taxonomy )` (registered taxonomies only,
    /// [`Terms::taxonomy_names`](crate::Terms::taxonomy_names)). Then, for a `term`, `array_intersect()` of its
    /// `term_id`, `name` and `slug` with `(array) $term`, compared as strings.
    ///
    /// The answer is a `bool`: RC2 returns `isset( … ) && count( … )`, and PHP's `&&` is always a bool, so no
    /// recording can show anything else.
    fn is_tax(
        &self,
        state: &mut QueryState,
        taxonomy: &PhpValue,
        term: &PhpValue,
    ) -> Result<bool, QueryError>;

    /// `is_feed( $feeds )` (L4488): the flag's truth when `feeds` is empty or the flag is off. Otherwise the `feed`
    /// var strictly in `(array) $feeds`, where the var `'feed'` stands for `get_default_feed()`
    /// ([`Request::default_feed`](crate::Request::default_feed)).
    fn is_feed(&self, state: &mut QueryState, feeds: &PhpValue) -> Result<bool, QueryError>;

    /// `is_front_page()` (L4528): `show_on_front` `'posts'` and `$this->is_home()`, or `show_on_front` `'page'`, a
    /// truthy `page_on_front` and `$this->is_page( page_on_front )`.
    fn is_front_page(&self, state: &mut QueryState) -> Result<bool, QueryError>;

    /// `is_privacy_policy()` (L4574): a truthy `wp_page_for_privacy_policy` and `$this->is_page()` of it.
    fn is_privacy_policy(&self, state: &mut QueryState) -> Result<bool, QueryError>;

    /// `is_page( $page )` (L4610): the queried post's `ID`, `post_title` or `post_name`. Then, for each value with a
    /// `/` past its first byte (`strpos()` is falsy at 0), `get_page_by_path()` of it, matched strictly by `ID`.
    fn is_page(&self, state: &mut QueryState, page: &PhpValue) -> Result<bool, QueryError>;

    /// `is_single( $post )` (L4745): as `is_page()`, with `get_page_by_path()` given the queried post's
    /// `post_type`.
    fn is_single(&self, state: &mut QueryState, post: &PhpValue) -> Result<bool, QueryError>;

    /// `is_singular( $post_types )` (L4800): the flag's truth when `post_types` is empty or the flag is off.
    /// Otherwise the queried post's `post_type` strictly in `(array) $post_types`.
    fn is_singular(
        &self,
        state: &mut QueryState,
        post_types: &PhpValue,
    ) -> Result<bool, QueryError>;

    /// `is_comments_popup()` (L4451): `_deprecated_function( 'is_comments_popup', '4.5.0' )`, then `false`.
    fn is_comments_popup(&self) -> Result<bool, QueryError>;
}
