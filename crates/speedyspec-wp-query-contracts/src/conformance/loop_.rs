//! The `WP_Query` loop, postdata and conditionals checks: WordPress 7.2-RC2's answers, globals and actions for a
//! loop built over the ports' neutral answers.

use std::fmt::Debug;
use std::rc::Rc;

use speedyspec_php_serialize::{PhpKey, PhpValue};
use speedyspec_wp_hooks_contracts::HookValue;

use super::{a as assoc, ensure, l as list, s};
use crate::{Globals, PostData, QueryConditionals, QueryLoop, QueryState};

/// What a case asks its loop to be built over: the answers the case needs beyond the neutral ones.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct LoopWorld {
    /// `get_option( $name )`'s answers, by name; every other option is unset (`false`).
    pub options: Vec<(&'static str, PhpValue)>,
    /// `array_keys( $wp_taxonomies )` ([`Terms::taxonomy_names`](crate::Terms::taxonomy_names)); none by default.
    pub taxonomies: Vec<PhpValue>,
    /// `get_page_by_path( $path, OBJECT, $post_type )`'s answers
    /// ([`PostObjects::page_by_path`](crate::PostObjects::page_by_path)), as `(path, post_type, post)`; null for any
    /// other path or post type. None by default.
    pub pages: Vec<(&'static str, &'static str, PhpValue)>,
}

/// The loop a factory built for one case, and what the case reads back from it.
pub struct LoopUnderTest {
    /// The loop and postdata methods.
    pub query_loop: Box<dyn QueryLoop>,
    /// The conditionals, over the same ports.
    pub conditionals: Box<dyn QueryConditionals>,
    /// The PHP globals both read and write: an in-memory map, every postdata global unset to begin with.
    pub globals: Rc<dyn Globals>,
    /// Drains the names of the actions fired since it was last called, in order (`do_action()` and
    /// `do_action_ref_array()`). The suite reads only `loop_start`, `loop_end`, `loop_no_results`, `the_post` and
    /// `comment_loop_start`, so other actions may be listed too.
    pub actions: Box<dyn Fn() -> Vec<String>>,
    /// Drains the `_deprecated_function( $function, $version )` notices raised since it was last called
    /// ([`Notices::query_deprecated_function`](crate::Notices::query_deprecated_function)), each as
    /// `"{function} {version}"`.
    pub notices: Box<dyn Fn() -> Vec<String>>,
}

/// The factory a case builds its loop with.
type Factory<'a> = dyn Fn(&LoopWorld) -> LoopUnderTest + 'a;

/// `actual == expected`, or the check fails showing both.
fn same<T: PartialEq + Debug + ?Sized>(check: &str, actual: &T, expected: &T) {
    ensure(check, actual == expected, || {
        format!("{actual:?}, expected {expected:?}")
    });
}

/// The answer of a call that must succeed, or the check fails showing the error.
fn ok<T, E: Debug>(check: &str, outcome: Result<T, E>) -> T {
    match outcome {
        Ok(value) => value,
        Err(error) => panic!("query check `{check}` failed: the call failed: {error:?}"),
    }
}

/// A string key.
fn key(name: &str) -> PhpKey {
    PhpKey::Str(name.as_bytes().to_vec())
}

/// A plain object of `class` with `properties` in order.
fn object(class: &str, properties: Vec<(&str, PhpValue)>) -> PhpValue {
    PhpValue::Object {
        class: class.into(),
        properties: properties
            .into_iter()
            .map(|(name, value)| (key(name), value))
            .collect(),
    }
}

/// A `WP_Post` as `get_post()` gives it, with the fields the loop reads.
fn post_with(id: i64, content: &str, date: &str, title: &str, name: &str, ty: &str) -> PhpValue {
    object(
        "WP_Post",
        vec![
            ("ID", PhpValue::Int(id)),
            ("post_author", s("1")),
            ("post_date", s(date)),
            ("post_content", s(content)),
            ("post_title", s(title)),
            ("post_name", s(name)),
            ("post_type", s(ty)),
        ],
    )
}

/// Post `id`, with `content`, dated 2026-11-30 10:20:30.
fn post(id: i64, content: &str) -> PhpValue {
    let title = format!("Post {id}");
    let name = format!("post-{id}");
    post_with(id, content, "2026-11-30 10:20:30", &title, &name, "post")
}

/// A state holding `posts` for the loop, `fields` `all`.
fn looping(posts: Vec<PhpValue>) -> QueryState {
    QueryState {
        post_count: Some(PhpValue::Int(posts.len() as i64)),
        posts: Some(list(posts)),
        query_vars: Some(assoc(vec![("fields", s("all"))])),
        ..QueryState::default()
    }
}

/// The postdata of a post dated 2026-11-30 with `pages`, on page `page`, nobody's author.
fn postdata(id: i64, pages: &[&str], page: PhpValue, more: i64) -> PostData {
    let numpages = pages.len() as i64;
    PostData {
        id,
        authordata: PhpValue::Bool(false),
        currentday: s("30.11.26"),
        currentmonth: s("11"),
        page,
        pages: list(pages.iter().map(|p| s(p)).collect()),
        multipage: i64::from(numpages > 1),
        more,
        numpages,
    }
}

/// `$GLOBALS[ $name ]`, or the check fails.
fn global(check: &str, under: &LoopUnderTest, name: &str) -> Option<PhpValue> {
    ok(check, under.globals.read_global(name))
}

/// The actions drained, keeping only the loop's own.
fn fired(under: &LoopUnderTest) -> Vec<String> {
    const LOOP_ACTIONS: [&str; 5] = [
        "loop_start",
        "loop_end",
        "loop_no_results",
        "the_post",
        "comment_loop_start",
    ];
    (under.actions)()
        .into_iter()
        .filter(|name| LOOP_ACTIONS.contains(&name.as_str()))
        .collect()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

/// Runs every `WP_Query` loop, postdata and conditionals check against the loops `make` builds, panicking naming
/// the failing check.
///
/// Each case calls `make` with the [`LoopWorld`] it needs; the factory builds a [`LoopUnderTest`] over the ports'
/// neutral answers and in-memory [`Globals`]:
/// - nothing hooked but what records `actions`; no options but the world's; the world's taxonomies;
/// - `get_page_by_path()` answering the world's `pages`, else null; `get_post()` and `get_post_type_object()`
///   null; `get_userdata()` `false`;
///   `_prime_post_caches()` and `update_post_author_caches()` nothing; `get_default_feed()` `'rss2'`;
/// - objects as plain values: a [`PhpValue::Object`]'s class matched by name (so a `WP_Post` is one) and its
///   properties read as they are;
/// - `$wp_query` a fresh main query (wp-settings.php L680–690), held in `globals` however the implementation
///   represents it, so the global `get_queried_object_id()` that `generate_postdata()` calls answers `0`.
///
/// Every `owner` is the hooks contract's null value. The answers, globals and actions are RC2's own, from its
/// `class-wp-query.php`, `query.php` and `plugin.php` run over the same answers.
pub fn query_loop_suite(make: &dyn Fn(&LoopWorld) -> LoopUnderTest) {
    loop_cases(make);
    postdata_cases(make);
    conditional_cases(make);
}

fn loop_cases(make: &Factory<'_>) {
    let owner = HookValue::Null;

    // have_posts() with no posts: before_loop cleared, loop_no_results once, never loop_end (L3886–3900).
    let check = "empty_loop_fires_no_results_once";
    let under = make(&LoopWorld::default());
    let mut state = QueryState {
        posts: Some(list(vec![])),
        ..QueryState::default()
    };
    same(
        check,
        &ok(check, under.query_loop.have_posts(&mut state, &owner)),
        &false,
    );
    same(check, &fired(&under), &names(&["loop_no_results"]));
    same(check, &state.before_loop, &Some(PhpValue::Bool(false)));
    same(check, &state.in_the_loop, &Some(PhpValue::Bool(false)));

    // Three posts: each the_post() moves the global $post on; the last have_posts() fires loop_end and rewinds,
    // so the loop can run again; next_post() past the end gives null (L3774–3912).
    let check = "three_posts_loop_then_rewinds";
    let under = make(&LoopWorld::default());
    let mut state = looping(vec![post(1, "One"), post(2, "Two"), post(3, "Three")]);
    let mut seen = Vec::new();
    while ok(check, under.query_loop.have_posts(&mut state, &owner)) {
        ok(check, under.query_loop.the_post(&mut state, &owner));
        seen.push((global(check, &under, "post"), state.current_post.clone()));
        same(check, &state.in_the_loop, &Some(PhpValue::Bool(true)));
        ensure(check, seen.len() <= 3, || "the loop did not end".into());
    }
    same(
        check,
        &seen,
        &vec![
            (Some(post(1, "One")), Some(PhpValue::Int(0))),
            (Some(post(2, "Two")), Some(PhpValue::Int(1))),
            (Some(post(3, "Three")), Some(PhpValue::Int(2))),
        ],
    );
    same(
        check,
        &fired(&under),
        &names(&["loop_start", "the_post", "the_post", "the_post", "loop_end"]),
    );
    same(check, &state.current_post, &Some(PhpValue::Int(-1)));
    same(check, &state.post, &Some(post(1, "One")));
    same(check, &state.in_the_loop, &Some(PhpValue::Bool(false)));
    same(check, &state.before_loop, &Some(PhpValue::Bool(false)));
    same(
        check,
        &ok(check, under.query_loop.have_posts(&mut state, &owner)),
        &true,
    );
    same(check, &fired(&under), &names(&[]));
    state.current_post = Some(PhpValue::Int(2));
    same(
        check,
        &ok(check, under.query_loop.next_post(&mut state)),
        &PhpValue::Null,
    );
    same(check, &state.current_post, &Some(PhpValue::Int(3)));
    same(check, &state.post, &Some(PhpValue::Null));

    // loop_start fires only for the first post, at current_post === -1 (L3827–3835).
    let check = "loop_start_only_first";
    let under = make(&LoopWorld::default());
    let mut state = looping(vec![post(1, "One"), post(2, "Two")]);
    ok(check, under.query_loop.the_post(&mut state, &owner));
    same(check, &fired(&under), &names(&["loop_start", "the_post"]));
    ok(check, under.query_loop.the_post(&mut state, &owner));
    same(check, &fired(&under), &names(&["the_post"]));

    // The comment loop: the global $comment, comment_loop_start at the first, and the rewind at the end
    // (L3922–3983). No comments: false, nothing moved.
    let check = "comment_loop_walks_and_rewinds";
    let under = make(&LoopWorld::default());
    let comment = |id: &str| object("stdClass", vec![("comment_ID", s(id))]);
    let mut state = QueryState {
        comments: Some(list(vec![comment("1"), comment("2")])),
        comment_count: Some(PhpValue::Int(2)),
        ..QueryState::default()
    };
    let mut walked = Vec::new();
    while ok(check, under.query_loop.have_comments(&mut state)) {
        ok(check, under.query_loop.the_comment(&mut state));
        walked.push((
            global(check, &under, "comment"),
            state.current_comment.clone(),
            fired(&under),
        ));
        ensure(check, walked.len() <= 2, || {
            "the comment loop did not end".into()
        });
    }
    same(
        check,
        &walked,
        &vec![
            (
                Some(comment("1")),
                Some(PhpValue::Int(0)),
                names(&["comment_loop_start"]),
            ),
            (Some(comment("2")), Some(PhpValue::Int(1)), names(&[])),
        ],
    );
    same(check, &state.current_comment, &Some(PhpValue::Int(-1)));
    same(check, &state.comment, &Some(comment("1")));
    let mut state = QueryState {
        comments: Some(list(vec![])),
        ..QueryState::default()
    };
    same(
        check,
        &ok(check, under.query_loop.have_comments(&mut state)),
        &false,
    );
    same(check, &state.current_comment, &Some(PhpValue::Int(-1)));
    same(check, &state.comment, &Some(PhpValue::Null));
}

fn postdata_cases(make: &Factory<'_>) {
    let owner = HookValue::Null;

    // the_post() sets the global $post, then setup_postdata() the nine globals, then fires the_post (L4901–4940).
    let check = "the_post_sets_global_post_and_postdata";
    let under = make(&LoopWorld::default());
    let mut state = looping(vec![post(5, "Hello")]);
    ok(check, under.query_loop.the_post(&mut state, &owner));
    same(
        check,
        &global(check, &under, "post"),
        &Some(post(5, "Hello")),
    );
    let expected = postdata(5, &["Hello"], PhpValue::Int(1), 0);
    let PhpValue::Array(elements) = expected.compact() else {
        unreachable!("compact() is an array");
    };
    for (name, value) in elements {
        let PhpKey::Str(name) = name else {
            unreachable!("compact() keys are names");
        };
        let name = String::from_utf8_lossy(&name).into_owned();
        same(
            &format!("{check} (${name})"),
            &global(check, &under, &name),
            &Some(value),
        );
    }
    same(check, &fired(&under), &names(&["loop_start", "the_post"]));
    same(check, &state.current_post, &Some(PhpValue::Int(0)));
    same(check, &state.post, &Some(post(5, "Hello")));
    same(check, &state.before_loop, &Some(PhpValue::Bool(false)));
    // No post: get_post( 0 ) is null, so false, and nothing is set up.
    same(
        check,
        &ok(
            check,
            under
                .query_loop
                .setup_postdata(&mut state, &owner, &PhpValue::Int(0)),
        ),
        &false,
    );
    same(check, &fired(&under), &names(&[]));

    // <!--nextpage--> with its newline forms and the block delimiters (L4996–5010).
    let check = "generate_postdata_splits_nextpage";
    let under = make(&LoopWorld::default());
    let mut state = QueryState::default();
    for (content, pages) in [
        (
            "One\n<!--nextpage-->\nTwo<!--nextpage-->\nThree\n<!--nextpage-->Four<!-- wp:nextpage --><!--nextpage--><!-- /wp:nextpage -->Five",
            &["One", "Two", "Three", "Four", "Five"][..],
        ),
        ("A<!--nextpage-->", &["A", ""][..]),
        ("No pages", &["No pages"][..]),
    ] {
        same(
            check,
            &ok(
                check,
                under
                    .query_loop
                    .generate_postdata(&mut state, &owner, &post(9, content)),
            ),
            &Some(postdata(9, pages, PhpValue::Int(1), 0)),
        );
    }
    same(
        check,
        &ok(
            check,
            under
                .query_loop
                .generate_postdata(&mut state, &owner, &PhpValue::Int(0)),
        ),
        &None,
    );

    // A leading <!--nextpage--> is dropped with substr( $content, 15 ), after the newline forms are folded.
    let check = "leading_nextpage_dropped";
    for (content, pages) in [
        ("<!--nextpage-->One<!--nextpage-->Two", &["One", "Two"][..]),
        ("\n<!--nextpage-->One", &["One"][..]),
        ("<!--nextpage-->", &[""][..]),
    ] {
        same(
            check,
            &ok(
                check,
                under
                    .query_loop
                    .generate_postdata(&mut state, &owner, &post(9, content)),
            ),
            &Some(postdata(9, pages, PhpValue::Int(1), 0)),
        );
    }

    // $more is 1 past page 1 of a paged post, and on a feed; $page is the var as it is, '' becoming 1 (L4978–5033).
    let check = "more_is_one_on_paged_multipage";
    let under = make(&LoopWorld::default());
    for (page, content, expected) in [
        (
            PhpValue::Int(2),
            "A<!--nextpage-->B",
            postdata(9, &["A", "B"], PhpValue::Int(2), 1),
        ),
        (
            PhpValue::Int(2),
            "A",
            postdata(9, &["A"], PhpValue::Int(2), 0),
        ),
        (
            s(""),
            "A<!--nextpage-->B",
            postdata(9, &["A", "B"], PhpValue::Int(1), 0),
        ),
        (
            s("3"),
            "A<!--nextpage-->B",
            postdata(9, &["A", "B"], s("3"), 1),
        ),
    ] {
        let mut state = QueryState {
            query_vars: Some(assoc(vec![("page", page)])),
            ..QueryState::default()
        };
        same(
            check,
            &ok(
                check,
                under
                    .query_loop
                    .generate_postdata(&mut state, &owner, &post(9, content)),
            ),
            &Some(expected),
        );
    }
    let mut feed = QueryState::default();
    feed.flags.is_feed = Some(PhpValue::Bool(true));
    same(
        check,
        &ok(
            check,
            under
                .query_loop
                .generate_postdata(&mut feed, &owner, &post(9, "A")),
        ),
        &Some(postdata(9, &["A"], PhpValue::Int(1), 1)),
    );

    // $currentday is sprintf( '%s.%s.%s' ) of post_date's substrings, short ones included (L4969–4973).
    let check = "currentday_format";
    let mut state = QueryState::default();
    for (date, day, month) in [
        ("2026-01-05 00:00:00", "05.01.26", "01"),
        ("2026-1", ".1.26", "1"),
    ] {
        let dated = post_with(9, "A", date, "Post 9", "post-9", "post");
        let data = ok(
            check,
            under
                .query_loop
                .generate_postdata(&mut state, &owner, &dated),
        );
        same(
            check,
            &data.map(|d| (d.currentday, d.currentmonth)),
            &Some((s(day), s(month))),
        );
    }

    // An empty date or the zero date leaves $currentday and $currentmonth false (L4963–4967).
    let check = "zero_date_is_false";
    for date in ["0000-00-00 00:00:00", "", "0"] {
        let dated = post_with(9, "A", date, "Post 9", "post-9", "post");
        let data = ok(
            check,
            under
                .query_loop
                .generate_postdata(&mut state, &owner, &dated),
        );
        same(
            check,
            &data.map(|d| (d.currentday, d.currentmonth)),
            &Some((PhpValue::Bool(false), PhpValue::Bool(false))),
        );
    }

    // reset_postdata() puts $this->post back in the global and sets it up; with no post it does nothing (L5155).
    let check = "reset_postdata_restores_global";
    let under = make(&LoopWorld::default());
    let mut state = QueryState {
        post: Some(post(4, "Four")),
        ..QueryState::default()
    };
    ok(check, under.globals.write_global("post", post(8, "Eight")));
    ok(check, under.query_loop.reset_postdata(&mut state, &owner));
    same(
        check,
        &global(check, &under, "post"),
        &Some(post(4, "Four")),
    );
    same(check, &global(check, &under, "id"), &Some(PhpValue::Int(4)));
    same(check, &fired(&under), &names(&["the_post"]));
    let mut empty = QueryState::default();
    ok(check, under.globals.write_global("post", post(8, "Eight")));
    ok(check, under.globals.write_global("id", PhpValue::Int(8)));
    ok(check, under.query_loop.reset_postdata(&mut empty, &owner));
    same(
        check,
        &global(check, &under, "post"),
        &Some(post(8, "Eight")),
    );
    same(check, &global(check, &under, "id"), &Some(PhpValue::Int(8)));
    same(check, &fired(&under), &names(&[]));
}

fn conditional_cases(make: &Factory<'_>) {
    let i = PhpValue::Int;
    let about = post_with(5, "x", "2026-11-30 10:20:30", "About Us", "about", "page");
    let paged = |queried: PhpValue| {
        let mut state = QueryState {
            queried_object: Some(queried),
            ..QueryState::default()
        };
        state.flags.is_page = Some(PhpValue::Bool(true));
        state
    };

    // is_page(): strval'd, strictly against ID, post_title and post_name (L4610–4631).
    let check = "is_page_matches_id_title_name";
    let under = make(&LoopWorld::default());
    let q = &under.conditionals;
    let mut state = paged(about.clone());
    for (page, expected) in [
        (s(""), true),
        (i(5), true),
        (s("5"), true),
        (PhpValue::Float(5.0), true),
        (s("About Us"), true),
        (s("about"), true),
        (list(vec![s("x"), s("about")]), true),
        (s("contact"), false),
        (PhpValue::Bool(true), false),
    ] {
        same(
            &format!("{check} ({page:?})"),
            &ok(check, q.is_page(&mut state, &page)),
            &expected,
        );
    }
    let mut off = QueryState::default();
    same(check, &ok(check, q.is_page(&mut off, &i(5))), &false);
    let mut nothing = paged(PhpValue::Bool(false));
    same(check, &ok(check, q.is_page(&mut nothing, &i(5))), &false);

    // A path is looked up only where strpos( $path, '/' ) is truthy: a slash at 0 is skipped, even where
    // get_page_by_path() would find the page. A found page must be the queried one, strictly by ID (L4633–4643).
    let check = "is_page_ignores_leading_slash_path";
    let other = post_with(6, "x", "2026-11-30 10:20:30", "Other", "other", "page");
    let routed = make(&LoopWorld {
        pages: vec![
            ("/about", "page", about.clone()),
            ("parent/about", "page", about.clone()),
            ("parent/other", "page", other),
        ],
        ..LoopWorld::default()
    });
    for (page, expected) in [
        (s("/about"), false),
        (s("parent/about"), true),
        (s("parent/other"), false),
        (s("parent/missing"), false),
        (list(vec![s("/about"), s("parent/about")]), true),
    ] {
        same(
            &format!("{check} ({page:?})"),
            &ok(check, routed.conditionals.is_page(&mut state, &page)),
            &expected,
        );
    }

    // is_single(): as is_page(), with get_page_by_path() given the queried post's post_type (L4745–4781).
    let check = "is_single_matches_id_title_name_and_typed_path";
    let hello = post_with(9, "x", "2026-11-30 10:20:30", "Hello", "hello", "post");
    let routed = make(&LoopWorld {
        pages: vec![
            ("2026/hello", "post", hello.clone()),
            ("/hello", "post", hello.clone()),
            ("2026/page-typed", "page", hello.clone()),
        ],
        ..LoopWorld::default()
    });
    let mut single = QueryState {
        queried_object: Some(hello.clone()),
        ..QueryState::default()
    };
    single.flags.is_single = Some(PhpValue::Bool(true));
    for (post, expected) in [
        (s(""), true),
        (i(9), true),
        (s("Hello"), true),
        (s("hello"), true),
        (s("nope"), false),
        (s("/hello"), false),
        (s("2026/hello"), true),
        (s("2026/page-typed"), false),
        (s("2026/missing"), false),
    ] {
        same(
            &format!("{check} ({post:?})"),
            &ok(check, routed.conditionals.is_single(&mut single, &post)),
            &expected,
        );
    }
    let mut off = QueryState {
        queried_object: Some(hello),
        ..QueryState::default()
    };
    same(
        check,
        &ok(check, routed.conditionals.is_single(&mut off, &i(9))),
        &false,
    );

    // is_tax(): the taxonomy must be registered (array_intersect with array_keys( $wp_taxonomies )), then the term
    // by id, name or slug, compared as strings (L4409–4441).
    let check = "is_tax_requires_registered_taxonomy";
    let term = object(
        "WP_Term",
        vec![
            ("term_id", i(3)),
            ("name", s("Red")),
            ("slug", s("red")),
            ("taxonomy", s("color")),
        ],
    );
    let taxed = || {
        let mut state = QueryState {
            queried_object: Some(term.clone()),
            ..QueryState::default()
        };
        state.flags.is_tax = Some(PhpValue::Bool(true));
        state
    };
    let unregistered = make(&LoopWorld::default());
    let mut state = taxed();
    for (taxonomy, term, expected) in [
        (s(""), s(""), true),
        (s("color"), s(""), false),
        (s("color"), s("red"), false),
    ] {
        same(
            &format!("{check} (unregistered {taxonomy:?} {term:?})"),
            &ok(
                check,
                unregistered
                    .conditionals
                    .is_tax(&mut state, &taxonomy, &term),
            ),
            &expected,
        );
    }
    let registered = make(&LoopWorld {
        taxonomies: vec![s("category"), s("color")],
        ..LoopWorld::default()
    });
    for (taxonomy, term, expected) in [
        (s("color"), s(""), true),
        (s("color"), s("red"), true),
        (s("color"), i(3), true),
        (s("color"), s("Red"), true),
        (s("color"), s("blue"), false),
        (s("shape"), s(""), false),
        (
            list(vec![s("shape"), s("color")]),
            list(vec![s("blue"), s("red")]),
            true,
        ),
    ] {
        same(
            &format!("{check} ({taxonomy:?} {term:?})"),
            &ok(
                check,
                registered.conditionals.is_tax(&mut state, &taxonomy, &term),
            ),
            &expected,
        );
    }
    let mut off = QueryState {
        queried_object: Some(term.clone()),
        ..QueryState::default()
    };
    same(
        check,
        &ok(
            check,
            registered
                .conditionals
                .is_tax(&mut off, &s("color"), &s("")),
        ),
        &false,
    );

    // is_front_page() for each show_on_front, and is_privacy_policy() (L4528–4581).
    let check = "is_front_page_posts_and_page";
    let mut home = QueryState::default();
    home.flags.is_home = Some(PhpValue::Bool(true));
    let mut not_home = QueryState::default();
    let none = make(&LoopWorld::default());
    same(
        check,
        &ok(check, none.conditionals.is_front_page(&mut home)),
        &false,
    );
    let posts = make(&LoopWorld {
        options: vec![("show_on_front", s("posts"))],
        ..LoopWorld::default()
    });
    same(
        check,
        &ok(check, posts.conditionals.is_front_page(&mut home)),
        &true,
    );
    same(
        check,
        &ok(check, posts.conditionals.is_front_page(&mut not_home)),
        &false,
    );
    let page = make(&LoopWorld {
        options: vec![("show_on_front", s("page")), ("page_on_front", s("7"))],
        ..LoopWorld::default()
    });
    same(
        check,
        &ok(
            check,
            page.conditionals.is_front_page(&mut paged(post(7, "x"))),
        ),
        &true,
    );
    same(
        check,
        &ok(
            check,
            page.conditionals.is_front_page(&mut paged(post(8, "x"))),
        ),
        &false,
    );
    same(
        check,
        &ok(check, page.conditionals.is_front_page(&mut home)),
        &false,
    );
    let page_zero = make(&LoopWorld {
        options: vec![("show_on_front", s("page")), ("page_on_front", s("0"))],
        ..LoopWorld::default()
    });
    same(
        check,
        &ok(
            check,
            page_zero
                .conditionals
                .is_front_page(&mut paged(post(7, "x"))),
        ),
        &false,
    );
    let privacy = make(&LoopWorld {
        options: vec![("wp_page_for_privacy_policy", s("7"))],
        ..LoopWorld::default()
    });
    same(
        check,
        &ok(
            check,
            privacy
                .conditionals
                .is_privacy_policy(&mut paged(post(7, "x"))),
        ),
        &true,
    );
    same(
        check,
        &ok(
            check,
            privacy
                .conditionals
                .is_privacy_policy(&mut paged(post(8, "x"))),
        ),
        &false,
    );
    same(
        check,
        &ok(
            check,
            none.conditionals
                .is_privacy_policy(&mut paged(post(7, "x"))),
        ),
        &false,
    );

    // is_feed(): the var 'feed' stands for get_default_feed(), 'rss2' (L4488–4498).
    let check = "is_feed_feed_means_default";
    let q = &none.conditionals;
    let feeding = |feed: &str| {
        let mut state = QueryState {
            query_vars: Some(assoc(vec![("feed", s(feed))])),
            ..QueryState::default()
        };
        state.flags.is_feed = Some(PhpValue::Bool(true));
        state
    };
    let mut state = feeding("feed");
    for (feeds, expected) in [
        (s(""), true),
        (s("rss2"), true),
        (s("atom"), false),
        (list(vec![s("atom"), s("rss2")]), true),
        (s("feed"), false),
    ] {
        same(
            &format!("{check} ({feeds:?})"),
            &ok(check, q.is_feed(&mut state, &feeds)),
            &expected,
        );
    }
    let mut atom = feeding("atom");
    same(check, &ok(check, q.is_feed(&mut atom, &s("atom"))), &true);
    same(check, &ok(check, q.is_feed(&mut atom, &s("rss2"))), &false);
    let mut off = QueryState::default();
    same(check, &ok(check, q.is_feed(&mut off, &s("atom"))), &false);
    same(check, &ok(check, q.is_feed(&mut off, &s(""))), &false);

    // is_comments_popup(): deprecated in 4.5.0, always false (L4451). __FUNCTION__ is the bare method name.
    let check = "is_comments_popup_is_false_and_deprecated";
    let _ = (none.notices)();
    same(check, &ok(check, q.is_comments_popup()), &false);
    same(
        check,
        &(none.notices)(),
        &vec!["is_comments_popup 4.5.0".to_owned()],
    );
}
