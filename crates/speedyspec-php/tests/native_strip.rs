//! Files under `BootOptions::strip_native_under` lose the function and class declarations (top level, or inside `if` blocks) the runtime
//! already declares natively, so a stock WordPress file that declares one of them loads instead of fataling with
//! "Cannot redeclare". Everything else in them, and every file elsewhere, compiles untouched.
//!
//! PHP boots once per process, so this file has its own `main()` (`harness = false`) and runs each case in order.
//! The cases that end in a fatal error come last, each in a fresh request.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;

use speedyspec_hooks::Value;
use speedyspec_hooks_memory::MemoryHooks;
use speedyspec_php::ext_php_rs::builders::{ClassBuilder, FunctionBuilder};
use speedyspec_php::{BootOptions, NativeArea, Php, PhpError, native};

/// Declares `ss_strip_probe()` and the class `SsStripProbe` natively.
struct ProbeArea;

impl NativeArea for ProbeArea {
    fn functions(&self) -> Vec<FunctionBuilder<'static>> {
        vec![native::function("ss_strip_probe", |_| {
            Ok(Value::Str("native".to_owned()))
        })]
    }

    fn register_classes(&self) -> Result<(), String> {
        ClassBuilder::new("SsStripProbe")
            // The engine points at the argument info for the life of the process.
            .registration(|_ce, arg_info| std::mem::forget(arg_info))
            .register()
            .map_err(|err| err.to_string())
    }
}

struct Dirs {
    root: PathBuf,
    outside: PathBuf,
}

type Case = fn(&Php, &Dirs) -> Result<(), String>;

const CASES: &[(&str, Case)] = &[
    ("strips_native_declarations_in_root", case_strips_in_root),
    (
        "strips_guarded_declarations_keeps_the_native",
        case_strips_guarded,
    ),
    ("strips_in_nested_lists_and_global_namespace", case_nested),
    (
        "strips_user_functions_declared_before_the_snapshot",
        case_runtime_function,
    ),
    (
        "strips_user_classes_declared_before_the_snapshot",
        case_runtime_class,
    ),
    ("keeps_names_not_yet_declared", case_fresh_names_kept),
    ("eval_from_a_root_file_is_stripped", case_eval_from_root),
    ("strips_in_alternative_syntax_if_else", case_if_alternative),
    ("strips_in_braced_if_elseif_else", case_if_elseif),
    ("strips_class_inside_if", case_class_in_if),
    (
        "function_exists_guard_keeps_the_native",
        case_guard_still_works,
    ),
    ("keeps_unknown_declarations_in_if", case_unknown_in_if),
    ("strips_in_nested_ifs", case_nested_ifs),
    ("strips_in_else_if_and_nested_if_bodies", case_else_if),
    ("strips_the_else_branch_that_runs", case_else_runs),
    ("strips_in_ifs_inside_a_namespace", case_if_in_namespace),
    // Fatal errors from here on; each runs in a fresh request.
    ("eval_outside_roots_is_untouched", case_eval_outside_roots),
    ("outside_root_function_fatals", case_outside_function_fatals),
    ("outside_root_class_fatals", case_outside_class_fatals),
    ("outside_root_if_fatals", case_outside_if_fatals),
    ("function_body_declaration_is_kept", case_function_body_kept),
    ("while_declaration_is_kept", case_while_kept),
    ("switch_declaration_is_kept", case_switch_kept),
    ("user_function_twice_fatals", case_user_twice_fatals),
    (
        "function_declared_after_the_snapshot_is_not_stripped",
        case_late_function_fatals,
    ),
    (
        "root_file_required_twice_fatals",
        case_required_twice_fatals,
    ),
];

/// Declared by PHP evaluated at the start of every request (outside the roots), the way the hooks and options
/// facades declare `add_filter()`: in the name snapshot taken at the first compile under a root.
const PRELOAD: &str = "<?php\n\
    function ss_runtime_fn() { return 'eval'; }\n\
    class SsRuntimeClass { const FROM = 'eval'; }\n";

const STRIP_SOURCE: &str = "<?php\n\
    function ss_strip_probe() { return 'php'; }\n\
    class SsStripProbe { public function php() {} }\n\
    function ss_keep() { return 'kept'; }\n";

fn write(dir: &Path, name: &str, source: &str) -> Result<PathBuf, String> {
    let path = dir.join(name);
    std::fs::write(&path, source).map_err(|e| format!("writing {}: {e}", path.display()))?;
    Ok(path)
}

fn eval(php: &Php, code: &str) -> Result<Value, String> {
    php.eval("t", code).map_err(|e| e.to_string())
}

fn eq(got: Value, want: Value) -> Result<(), String> {
    if got == want {
        Ok(())
    } else {
        Err(format!("got {got:?}, want {want:?}"))
    }
}

fn expect_fatal(result: Result<Value, PhpError>, needle: &str) -> Result<(), String> {
    match result {
        Err(PhpError::Fatal { message, .. }) if message.contains(needle) => Ok(()),
        other => Err(format!(
            "expected a fatal error with {needle:?}, got {other:?}"
        )),
    }
}

fn case_strips_in_root(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(&dirs.root, "strip.php", STRIP_SOURCE)?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )?;
    eq(
        eval(
            php,
            "return (new ReflectionFunction('ss_strip_probe'))->isInternal();",
        )?,
        Value::Bool(true),
    )?;
    eq(
        eval(
            php,
            "return (new ReflectionClass('SsStripProbe'))->isInternal();",
        )?,
        Value::Bool(true),
    )?;
    eq(
        eval(php, "return method_exists('SsStripProbe', 'php');")?,
        Value::Bool(false),
    )?;
    eq(eval(php, "return ss_keep();")?, Value::Str("kept".into()))
}

fn case_strips_guarded(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "guarded.php",
        "<?php\n\
         if ( ! function_exists( 'ss_strip_probe' ) ) { function ss_strip_probe() { return 'php'; } }\n\
         if ( ! class_exists( 'SsStripProbe' ) ) { class SsStripProbe {} }\n\
         function ss_guarded_keep() { return 'guarded'; }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )?;
    eq(
        eval(php, "return ss_guarded_keep();")?,
        Value::Str("guarded".into()),
    )
}

fn case_nested(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let braces = write(
        &dirs.root,
        "braces.php",
        "<?php\n{ function ss_strip_probe() {} class SsStripProbe {} }\nfunction ss_braces_keep() { return 1; }\n",
    )?;
    php.require(&braces)
        .map_err(|e| format!("require braces: {e}"))?;
    let namespaces = write(
        &dirs.root,
        "namespaces.php",
        "<?php\n\
         namespace SsStripNs { function ss_strip_probe() { return 'ns'; } class SsStripProbe {} }\n\
         namespace { function ss_strip_probe() {} class SsStripProbe {} }\n",
    )?;
    php.require(&namespaces)
        .map_err(|e| format!("require namespaces: {e}"))?;
    eq(
        eval(php, "return \\SsStripNs\\ss_strip_probe();")?,
        Value::Str("ns".into()),
    )?;
    eq(
        eval(php, "return class_exists('SsStripNs\\\\SsStripProbe');")?,
        Value::Bool(true),
    )?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )
}

fn case_runtime_function(php: &Php, dirs: &Dirs) -> Result<(), String> {
    // Declared by the preload (PRELOAD), before the first compile under a root.
    let file = write(
        &dirs.root,
        "runtime_fn.php",
        "<?php\nfunction ss_runtime_fn() { return 'file'; }\nfunction ss_runtime_fn_keep() { return 'kept'; }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_runtime_fn();")?,
        Value::Str("eval".into()),
    )?;
    eq(
        eval(php, "return ss_runtime_fn_keep();")?,
        Value::Str("kept".into()),
    )
}

fn case_runtime_class(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "runtime_class.php",
        "<?php\nclass SsRuntimeClass { const FROM = 'file'; }\nfunction ss_runtime_class_keep() { return 'kept'; }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return SsRuntimeClass::FROM;")?,
        Value::Str("eval".into()),
    )?;
    eq(
        eval(php, "return ss_runtime_class_keep();")?,
        Value::Str("kept".into()),
    )
}

fn case_fresh_names_kept(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "fresh.php",
        "<?php\nfunction ss_fresh_fn() { return 'file'; }\nclass SsFreshClass { const FROM = 'file'; }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_fresh_fn();")?,
        Value::Str("file".into()),
    )?;
    eq(
        eval(php, "return SsFreshClass::FROM;")?,
        Value::Str("file".into()),
    )
}

/// Code eval'd by a file under a root is compiled under that file's name (`file.php(1) : eval()'d code`), so it is
/// stripped too.
fn case_eval_from_root(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "evals.php",
        "<?php\nreturn eval( 'function ss_strip_probe() { return \"php\"; } return ss_strip_probe();' );\n",
    )?;
    eq(
        php.require(&file).map_err(|e| format!("require: {e}"))?,
        Value::Str("native".into()),
    )
}

/// The stock `wp-includes/utf8.php` shape: the same declaration in both branches of `if : else : endif`.
fn case_if_alternative(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "if_alternative.php",
        "<?php\n\
         if ( extension_loaded( 'standard' ) ) :\n\
             function ss_strip_probe() { return 'php-a'; }\n\
         else :\n\
             function ss_strip_probe() { return 'php-b'; }\n\
         endif;\n\
         function ss_if_alt_keep() { return 'kept'; }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )?;
    eq(
        eval(php, "return ss_if_alt_keep();")?,
        Value::Str("kept".into()),
    )
}

fn case_if_elseif(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "if_elseif.php",
        "<?php\n\
         if ( ! extension_loaded( 'standard' ) ) { function ss_strip_probe() { return 'a'; } }\n\
         elseif ( extension_loaded( 'standard' ) ) { function ss_strip_probe() { return 'b'; } }\n\
         else { function ss_strip_probe() { return 'c'; } }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )
}

fn case_class_in_if(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "class_in_if.php",
        "<?php\nif ( true ) { class SsStripProbe { public function php() {} } }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return method_exists('SsStripProbe', 'php');")?,
        Value::Bool(false),
    )
}

/// The branch a `function_exists` guard protects is emptied; nothing fatals and the native stays.
fn case_guard_still_works(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "guard_if.php",
        "<?php\nif ( ! function_exists( 'ss_strip_probe' ) ) { function ss_strip_probe() { return 'php'; } }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )
}

fn case_unknown_in_if(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "unknown_in_if.php",
        "<?php\nif ( true ) { function ss_if_unknown() { return 'kept'; } class SsIfUnknown {} }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_if_unknown();")?,
        Value::Str("kept".into()),
    )?;
    eq(
        eval(php, "return class_exists('SsIfUnknown');")?,
        Value::Bool(true),
    )
}

fn case_nested_ifs(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "nested_ifs.php",
        "<?php\nif ( true ) { if ( true ) { function ss_strip_probe() {} } else { class SsStripProbe {} } }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )
}

/// `else if` (two words) and `if (a) if (b)` have another `if` as the branch body, not a statement list; the
/// `else if` branch is the one that runs.
fn case_else_if(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "else_if.php",
        "<?php\n\
         if ( ! extension_loaded( 'standard' ) ) { function ss_strip_probe() { return 'a'; } }\n\
         else if ( extension_loaded( 'standard' ) ) { function ss_strip_probe() { return 'b'; } }\n\
         else { function ss_strip_probe() { return 'c'; } }\n\
         if ( true ) if ( true ) { class SsStripProbe { public function php() {} } }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )?;
    eq(
        eval(php, "return method_exists('SsStripProbe', 'php');")?,
        Value::Bool(false),
    )
}

/// The `else` branch is the one that runs.
fn case_else_runs(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "else_runs.php",
        "<?php\n\
         if ( ! extension_loaded( 'standard' ) ) { function ss_strip_probe() { return 'a'; } }\n\
         else { function ss_strip_probe() { return 'c'; } }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )
}

/// An `if` inside a namespace block strips against the namespaced name only.
fn case_if_in_namespace(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "if_namespace.php",
        "<?php\n\
         namespace SsIfNs { if ( true ) { function ss_strip_probe() { return 'ns'; } } }\n\
         namespace { if ( true ) { function ss_strip_probe() {} } }\n",
    )?;
    php.require(&file).map_err(|e| format!("require: {e}"))?;
    eq(
        eval(php, "return \\SsIfNs\\ss_strip_probe();")?,
        Value::Str("ns".into()),
    )?;
    eq(
        eval(php, "return ss_strip_probe();")?,
        Value::Str("native".into()),
    )
}

/// Code eval'd from Rust (named by its label, outside every root) is never stripped: redeclaring a native fatals.
fn case_eval_outside_roots(php: &Php, _: &Dirs) -> Result<(), String> {
    expect_fatal(
        php.eval("t", "function ss_strip_probe() {}"),
        "Cannot redeclare",
    )
}

fn case_outside_function_fatals(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(&dirs.outside, "strip.php", STRIP_SOURCE)?;
    expect_fatal(php.require(&file), "Cannot redeclare")
}

fn case_outside_class_fatals(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(&dirs.outside, "class.php", "<?php\nclass SsStripProbe {}\n")?;
    expect_fatal(php.require(&file), "SsStripProbe")
}

fn case_outside_if_fatals(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.outside,
        "if.php",
        "<?php\nif ( true ) { function ss_strip_probe() {} }\n",
    )?;
    expect_fatal(php.require(&file), "Cannot redeclare")
}

/// Declarations in a function body are not followed: calling the function redeclares the native.
fn case_function_body_kept(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "function_body.php",
        "<?php\nfunction ss_outer() { function ss_strip_probe() {} }\nss_outer();\n",
    )?;
    expect_fatal(php.require(&file), "Cannot redeclare")
}

fn case_while_kept(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "while.php",
        "<?php\n$i = 0;\nwhile ( $i++ < 1 ) { function ss_strip_probe() {} }\n",
    )?;
    expect_fatal(php.require(&file), "Cannot redeclare")
}

fn case_switch_kept(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "switch.php",
        "<?php\nswitch ( 1 ) { case 1: function ss_strip_probe() {} }\n",
    )?;
    expect_fatal(php.require(&file), "Cannot redeclare")
}

fn case_user_twice_fatals(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "twice.php",
        "<?php\nfunction ss_user_twice() {}\nfunction ss_user_twice() {}\n",
    )?;
    expect_fatal(php.require(&file), "ss_user_twice")
}

/// A name a plugin outside the roots declares after the snapshot is not stripped from a root file: stock WordPress
/// fatals, and so does this (opcache must never cache a copy stripped because of one request's plugins).
fn case_late_function_fatals(php: &Php, dirs: &Dirs) -> Result<(), String> {
    eval(php, "function ss_late_fn() { return 'eval'; }")?;
    let file = write(
        &dirs.root,
        "late.php",
        "<?php\nfunction ss_late_fn() { return 'file'; }\n",
    )?;
    expect_fatal(php.require(&file), "Cannot redeclare")
}

/// A root file's own names are not in the snapshot, so requiring it twice fatals as in stock PHP.
fn case_required_twice_fatals(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "twice_required.php",
        "<?php\nfunction ss_required_twice() {}\n",
    )?;
    php.require(&file)
        .map_err(|e| format!("first require: {e}"))?;
    expect_fatal(php.require(&file), "Cannot redeclare")
}

fn main() -> ExitCode {
    let temp = tempfile::tempdir().expect("a temp dir");
    let dirs = Dirs {
        root: temp.path().join("root"),
        outside: temp.path().join("outside"),
    };
    std::fs::create_dir_all(&dirs.root).expect("the root");
    std::fs::create_dir_all(&dirs.outside).expect("the outside dir");

    let php = match Php::boot(BootOptions {
        hooks: Rc::new(MemoryHooks::new()),
        preload: &[("preload", PRELOAD)],
        areas: vec![Rc::new(ProbeArea)],
        strip_native_under: vec![dirs.root.clone()],
    }) {
        Ok(php) => php,
        Err(err) => {
            println!("FAILED: boot: {err}");
            return ExitCode::FAILURE;
        }
    };
    let mut failed = 0;
    let mut fresh = false;
    for (name, case) in CASES {
        if fresh && let Err(err) = php.restart_request() {
            println!("FAILED: {name}: restarting the request: {err}");
            failed += 1;
            continue;
        }
        let result = case(&php, &dirs);
        fresh = php.poisoned() || result.is_err() || fresh;
        match result {
            Ok(()) => println!("ok: {name}"),
            Err(why) => {
                failed += 1;
                println!("FAILED: {name}: {why}");
            }
        }
    }
    drop(php);
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
