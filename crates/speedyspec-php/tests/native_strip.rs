//! Files under `BootOptions::strip_native_under` lose the top-level function and class declarations the runtime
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
    ("keeps_guarded_declarations", case_keeps_guarded),
    ("strips_in_nested_lists_and_global_namespace", case_nested),
    // Fatal errors from here on; each runs in a fresh request.
    ("eval_is_never_stripped", case_eval_untouched),
    ("outside_root_function_fatals", case_outside_function_fatals),
    ("outside_root_class_fatals", case_outside_class_fatals),
    (
        "declaration_inside_if_is_untouched",
        case_inside_if_untouched,
    ),
    ("user_function_twice_fatals", case_user_twice_fatals),
];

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

fn case_keeps_guarded(php: &Php, dirs: &Dirs) -> Result<(), String> {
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

fn case_eval_untouched(php: &Php, _: &Dirs) -> Result<(), String> {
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

fn case_inside_if_untouched(php: &Php, dirs: &Dirs) -> Result<(), String> {
    let file = write(
        &dirs.root,
        "if_true.php",
        "<?php\nif ( true ) { function ss_strip_probe() {} }\n",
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
        preload: &[],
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
