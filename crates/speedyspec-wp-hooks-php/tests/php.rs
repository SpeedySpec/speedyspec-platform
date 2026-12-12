//! WordPress's hook functions, WP_Hook and the hook globals from PHP, over the Rust Hook API.
//!
//! PHP boots once per process, so this test has its own `main()` (`harness = false`) and runs each case in order.

use std::rc::Rc;

use speedyspec_container::Container;
use speedyspec_container_php::ContainerArea;
use speedyspec_hooks_memory::MemoryHooks;
use speedyspec_php::{BootOptions, NativeArea, Php, PhpError};
use speedyspec_php_ext::{Value, boundary_crossings, twins_area};
use speedyspec_wp_hooks_contracts::{Callback, HookName, HookValue};
use speedyspec_wp_hooks_memory::MemoryHookStore;
use speedyspec_wp_hooks_php::WpHooksArea;

/// A runner of the hook scenarios through these functions (nothing to load: they are native).
fn hooks_scenario_runner(php: Php) -> speedyspec_compat::PhpRunner {
    speedyspec_compat::PhpRunner::new(php, |_| Ok(()))
}

fn check(name: &str, ok: bool, detail: impl std::fmt::Debug) {
    if ok {
        println!("ok: {name}");
    } else {
        eprintln!("FAIL: {name}: {detail:?}");
        std::process::exit(1);
    }
}

fn is(result: &Result<Value, PhpError>, expected: Value) -> bool {
    matches!(result, Ok(value) if *value == expected)
}

fn s(v: &str) -> HookValue {
    HookValue::Str(v.into())
}

fn suffix(label: &'static str) -> Callback {
    Callback::rust(
        &format!("rust-{label}"),
        move |args: &[HookValue]| match args.first() {
            Some(HookValue::Str(v)) => Ok(HookValue::Str(format!("{v}-{label}"))),
            _ => Ok(HookValue::Null),
        },
    )
}

fn main() {
    let container = Rc::new(Container::new());
    let memory = Rc::new(MemoryHookStore::new());
    let hooks = WpHooksArea::new(container.clone(), memory.clone());
    let api = hooks.api();
    // A worker callback, registered before any request.
    api.add_filter(
        &HookName::from("kept"),
        suffix("worker"),
        &HookValue::Int(10),
        1,
    )
    .unwrap();

    let areas: Vec<Rc<dyn NativeArea>> = vec![
        twins_area(),
        Rc::new(ContainerArea::new("demo", container.clone())),
        Rc::new(hooks),
    ];
    let php = Php::boot(BootOptions {
        hooks: Rc::new(MemoryHooks::new()),
        preload: &[],
        areas,
        strip_native_under: Vec::new(),
    })
    .expect("PHP boots");
    let mut runner = hooks_scenario_runner(php);

    // rust_caller_with_rust_callbacks_never_enters_php
    api.add_filter(&HookName::from("rust"), suffix("a"), &HookValue::Int(10), 1)
        .unwrap();
    api.add_filter(&HookName::from("rust"), suffix("b"), &HookValue::Int(5), 1)
        .unwrap();
    let before = boundary_crossings();
    let filtered = api
        .apply_filters(&HookName::from("rust"), s("x"), vec![])
        .unwrap();
    check(
        "rust_caller_with_rust_callbacks_never_enters_php",
        filtered == s("x-b-a") && boundary_crossings() == before,
        (filtered, boundary_crossings() - before),
    );

    // php_and_rust_callbacks_share_one_priority_order
    api.add_filter(
        &HookName::from("mixed"),
        suffix("rust"),
        &HookValue::Int(10),
        1,
    )
    .unwrap();
    let php = runner.php();
    let from_php = php.eval(
        "t",
        r#"add_filter('mixed', fn ($v) => "$v-php5", 5);
           add_filter('mixed', fn ($v) => "$v-php15", 15);
           return apply_filters('mixed', 'x');"#,
    );
    // A PHP callback's result passes through unconverted; a Rust caller reads it.
    let from_rust = api
        .apply_filters(&HookName::from("mixed"), s("y"), vec![])
        .unwrap()
        .read()
        .into_owned();
    check(
        "php_and_rust_callbacks_share_one_priority_order",
        is(&from_php, s("x-php5-rust-php15")) && from_rust == s("y-php5-rust-php15"),
        (&from_php, &from_rust),
    );

    // wp_filter_reads_and_iterates_like_wordpress
    let read = php.eval(
        "t",
        r#"global $wp_filter, $wp_actions, $wp_current_filter;
           $cb = fn ($v) => $v;
           add_filter('f', $cb, 7, 2);
           do_action('act');
           $hook = $wp_filter['f'];
           $names = [];
           foreach ($wp_filter as $name => $h) { $names[] = $name; }
           $wp_current_filter[] = 'pushed';
           $current = current_filter();
           unset($wp_current_filter[0]);
           return [
               isset($wp_filter['f']), !isset($wp_filter['nope']), $hook instanceof WP_Hook, $hook === $wp_filter['f'],
               $wp_filter['f'][7][array_key_first($wp_filter['f'][7])]['accepted_args'],
               $wp_filter['f'][7][array_key_first($wp_filter['f'][7])]['function'] === $cb,
               in_array('f', $names, true), count($wp_filter) === count($names),
               $wp_actions['act'], $current, current_filter(), $hook->has_filter('f', $cb),
           ];"#,
    );
    let expected = Value::Array(
        [
            Value::Bool(true),
            Value::Bool(true),
            Value::Bool(true),
            Value::Bool(true),
            Value::Int(2),
            Value::Bool(true),
            Value::Bool(true),
            Value::Bool(true),
            Value::Int(1),
            s("pushed"),
            Value::Bool(false),
            Value::Int(7),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, v)| (speedyspec_php_ext::Key::Int(i as i64), v))
        .collect(),
    );
    check(
        "wp_filter_reads_and_iterates_like_wordpress",
        is(&read, expected),
        &read,
    );

    // php_callbacks_cleared_at_request_end_rust_kept
    php.eval("t", r#"add_filter('kept', fn ($v) => "$v-php");"#)
        .unwrap();
    let during = php.eval("t", "return apply_filters('kept', 'x');");
    php.restart_request().unwrap();
    let after = php.eval("t", "return apply_filters('kept', 'x');");
    let mixed = api
        .apply_filters(&HookName::from("mixed"), s("y"), vec![])
        .unwrap();
    check(
        "php_callbacks_cleared_at_request_end_rust_kept",
        is(&during, s("x-worker-php")) && is(&after, s("x-worker")) && mixed == s("y"),
        (&during, &after, &mixed),
    );

    // empty_hooks_never_enter_php: no callbacks, no `all` hook: counted, value handed straight back
    let crossings_of = |code: &str| {
        let before = boundary_crossings();
        let result = php.eval("t", code);
        (result, boundary_crossings() - before)
    };
    // The loop alone, returning a fresh array as the measured code does (releasing it is one crossing).
    let (_, a_loop) = crossings_of(
        r#"$big = range(1, 100); for ($i = 0; $i < 100; $i++) { $x = $big; } return [$x === $big, count($x), 1];"#,
    );
    let (empty, empty_hooks) = crossings_of(
        r#"$big = range(1, 100);
           for ($i = 0; $i < 100; $i++) { $x = apply_filters('nothing', $big, 1); do_action('nothing_either', $big); }
           return [$x === $big, did_filter('nothing'), did_action('nothing_either')];"#,
    );
    check(
        "empty_hooks_never_enter_php",
        is(
            &empty,
            Value::Array(vec![
                (speedyspec_php_ext::Key::Int(0), Value::Bool(true)),
                (speedyspec_php_ext::Key::Int(1), Value::Int(100)),
                (speedyspec_php_ext::Key::Int(2), Value::Int(100)),
            ]),
        ) && empty_hooks == a_loop,
        (&empty, empty_hooks, a_loop),
    );

    // a_php_callback_is_one_crossing: plus one push and one pop of $wp_current_filter per run
    php.eval("t", r#"add_filter('one', fn ($v) => $v); add_action('one_action', fn ($a, $b) => null, 10, 2);"#)
        .unwrap();
    let (_, plain_loop) =
        crossings_of(r#"$big = range(1, 100); for ($i = 0; $i < 100; $i++) { $x = $big; }"#);
    let (_, filters) = crossings_of(
        r#"$big = range(1, 100); for ($i = 0; $i < 100; $i++) { $x = apply_filters('one', $big); }"#,
    );
    let (_, actions) = crossings_of(
        r#"$big = range(1, 100); for ($i = 0; $i < 100; $i++) { do_action('one_action', $big, 2); }"#,
    );
    check(
        "a_php_callback_is_one_crossing",
        filters - plain_loop == 300 && actions - plain_loop == 300,
        (filters - plain_loop, actions - plain_loop),
    );

    // named_callbacks_keep_their_reference: calling a function by name through the cached call takes nothing from
    // the name
    let refcounts = php.eval(
        "t",
        r#"function speedyspec_named_cb($v) { return "$v-named"; }
           $name = 'speedyspec_' . 'named_cb';
           $dump = function () use (&$name) { ob_start(); debug_zval_dump($name); return ob_get_clean(); };
           add_filter('named', $name);
           $before = $dump();
           $x = apply_filters('named', 'x');
           $y = apply_filters('named', 'y');
           $after = $dump();
           remove_filter('named', $name);
           return [$before === $after, $x, $y];"#,
    );
    check(
        "named_callbacks_keep_their_reference",
        is(
            &refcounts,
            Value::Array(vec![
                (speedyspec_php_ext::Key::Int(0), Value::Bool(true)),
                (speedyspec_php_ext::Key::Int(1), s("x-named")),
                (speedyspec_php_ext::Key::Int(2), s("y-named")),
            ]),
        ),
        &refcounts,
    );

    // non_ascii_names_meet_across_the_boundary: a name Rust hashes and the same name PHP hashed are one hook. PHP
    // adds a byte left over after its 8-byte blocks as a C `char` (signed on x86_64 and Apple arm64), so the names
    // put non-ASCII bytes at every offset of a block and of the tail.
    let mut names: Vec<String> = (0..18)
        .map(|n| format!("{}\u{e9}", "a".repeat(n)))
        .collect();
    names.extend(
        [
            "\u{e9}x",
            "x\u{e9}",
            "labels_\u{e9}x",
            "taxonomy_labels_\u{e9}x",
            "pre_option_\u{e9}x",
            "pre_option_\u{e9}\u{e9}_taxonomy_args",
            "\u{65e5}\u{672c}\u{8a9e}",
            "f\u{ef}lter_\u{f1}ame_\u{fc}ml\u{e4}ut_\u{e9}",
            "emoji_\u{1f642}",
            "\u{1f642}\u{1f642}\u{1f642}",
        ]
        .map(String::from),
    );
    let mut missed = Vec::new();
    for (i, name) in names.iter().enumerate() {
        // PHP adds, Rust fires.
        let php_name = format!("php_{i}_{name}");
        php.eval(
            "t",
            &format!(r#"add_filter('{php_name}', fn ($v) => "$v-php");"#),
        )
        .unwrap();
        let from_rust = api
            .apply_filters(&HookName::from(php_name.as_str()), s("x"), vec![])
            .unwrap()
            .read()
            .into_owned();
        if from_rust != s("x-php") {
            missed.push((php_name, format!("{from_rust:?}")));
        }
        // Rust adds, PHP fires (with a name PHP builds at run time, hashed then).
        let rust_name = format!("rust_{i}_{name}");
        api.add_filter(
            &HookName::from(rust_name.as_str()),
            suffix("rust"),
            &HookValue::Int(10),
            1,
        )
        .unwrap();
        let from_php = php.eval(
            "t",
            &format!(r#"return apply_filters('rust_' . {i} . '_{name}', 'x');"#),
        );
        if !is(&from_php, s("x-rust")) {
            missed.push((rust_name, format!("{from_php:?}")));
        }
    }
    check(
        "non_ascii_names_meet_across_the_boundary",
        missed.is_empty(),
        &missed,
    );

    // ref_array_arguments_keep_their_references: a callback taking an argument by reference changes the caller's
    // variable, as `WP_Hook` does through `call_user_func_array()` (`check_passwords` blanks `$pass1` this way)
    let by_ref = php.eval(
        "t",
        r#"add_action('by_ref', function ($user, &$pass1, &$pass2) { $pass1 = ''; $pass2 .= '-changed'; }, 10, 3);
           add_action('by_ref', function ($user, $pass1, $pass2) { $GLOBALS['seen'] = [$pass1, $pass2]; }, 20, 3);
           $user = 'admin'; $pass1 = 'secret'; $pass2 = 'other'; $count = 1;
           do_action_ref_array('by_ref', array($user, &$pass1, &$pass2));

           add_filter('by_ref_filter', function ($value, &$count) { $count++; return "$value-filtered"; }, 10, 2);
           $filtered = apply_filters_ref_array('by_ref_filter', array('v', &$count));

           $hook = new WP_Hook();
           $hook->add_filter('direct', function (&$n) { $n *= 10; }, 10, 1);
           $n = 4;
           $args = array(&$n);
           $hook->do_action($args);
           return [$pass1, $pass2, $GLOBALS['seen'], $filtered, $count, $n];"#,
    );
    let int = |i: i64| speedyspec_php_ext::Key::Int(i);
    check(
        "ref_array_arguments_keep_their_references",
        is(
            &by_ref,
            Value::Array(vec![
                (int(0), s("")),
                (int(1), s("other-changed")),
                (
                    int(2),
                    Value::Array(vec![(int(0), s("")), (int(1), s("other-changed"))]),
                ),
                (int(3), s("v-filtered")),
                (int(4), Value::Int(2)),
                (int(5), Value::Int(40)),
            ]),
        ),
        &by_ref,
    );

    // ref_array_filters_write_back_the_value: `WP_Hook::apply_filters()` assigns `$args[0] = $value` before each
    // callback, which writes every filtered value but the last into the caller's `array( &$value )` variable; a
    // reference to a typed property coerces the value or throws WordPress's TypeError
    let write_back = php.eval(
        "t",
        r#"$value = 'x'; $log = [];
           add_filter('wb', function ($v) use (&$value, &$log) { $log[] = $value; return "$v-1"; });
           add_filter('wb', function ($v) use (&$value, &$log) { $log[] = $value; return "$v-2"; }, 20);
           add_filter('wb', function ($v) use (&$value, &$log) { $log[] = $value; return "$v-3"; }, 30);
           $result = apply_filters_ref_array('wb', array(&$value));
           $seen = $log;

           $plain = 'p';
           $by_value = apply_filters_ref_array('wb', array($plain));

           $o = new class { public int $n = 1; };
           add_filter('typed', fn ($v) => '5');
           add_filter('typed', fn ($v) => 'not a number', 20);
           add_filter('typed', fn ($v) => 7, 30);
           try {
               apply_filters_ref_array('typed', array(&$o->n));
               $error = 'none';
           } catch (TypeError $e) {
               $error = $e->getMessage();
           }
           return [$result, $value, $seen, $by_value, $plain, $o->n, $error];"#,
    );
    check(
        "ref_array_filters_write_back_the_value",
        is(
            &write_back,
            Value::Array(vec![
                (int(0), s("x-1-2-3")),
                (int(1), s("x-1-2")),
                (
                    int(2),
                    Value::Array(vec![
                        (int(0), s("x")),
                        (int(1), s("x-1")),
                        (int(2), s("x-1-2")),
                    ]),
                ),
                (int(3), s("p-1-2-3")),
                (int(4), s("p")),
                (int(5), Value::Int(5)),
                (
                    int(6),
                    s(
                        "Cannot assign string to reference held by property class@anonymous::$n of type int",
                    ),
                ),
            ]),
        ),
        &write_back,
    );

    // rust_callbacks_read_referenced_arguments: a Rust callback reads an argument passed by reference as its value
    api.add_filter(
        &HookName::from("by_ref_rust"),
        Callback::rust("rust-by-ref", |args: &[HookValue]| {
            Ok(match args.get(1).map(|v| v.read().into_owned()) {
                Some(HookValue::Int(n)) => HookValue::Int(n + 1),
                other => HookValue::Str(format!("{other:?}")),
            })
        }),
        &HookValue::Int(10),
        2,
    )
    .unwrap();
    let rust_read = php.eval(
        "t",
        r#"$n = 41; return apply_filters_ref_array('by_ref_rust', array('v', &$n));"#,
    );
    check(
        "rust_callbacks_read_referenced_arguments",
        is(&rust_read, Value::Int(42)),
        &rust_read,
    );

    // replayed_scenarios_match_wordpress, with no worker callbacks (a fresh WordPress has none)
    api.remove_all_filters(&HookName::from("kept"), None)
        .unwrap();
    let mismatches = speedyspec_compat::replay("hooks", &mut runner);
    for mismatch in &mismatches {
        let text = mismatch.to_string();
        eprintln!("mismatch: {}", &text[..text.floor_char_boundary(700)]);
    }
    check(
        "replayed_scenarios_match_wordpress",
        mismatches.is_empty(),
        mismatches.len(),
    );
}
