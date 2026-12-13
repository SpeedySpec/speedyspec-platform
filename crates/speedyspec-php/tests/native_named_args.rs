//! PHP 8 named arguments on native functions behave as on the WordPress PHP functions they replace.
//!
//! Each native function here has a userland twin declared with the same signature (copied from WordPress:
//! `load_plugin_textdomain( $domain, $deprecated = false, $plugin_rel_path = false )` in l10n.php and
//! `wp_sprintf( $pattern, ...$args )` in formatting.php) that returns `func_get_args()`. Every call runs against both,
//! and the outcome (the arguments the body saw, or the error thrown) must match, with the function name masked.
//!
//! PHP boots once per process, so this file has its own `main()` (`harness = false`) and runs each case in order.

use std::process::ExitCode;
use std::rc::Rc;

use speedyspec_hooks::{Key, Value};
use speedyspec_hooks_memory::MemoryHooks;
use speedyspec_php::ext_php_rs::builders::FunctionBuilder;
use speedyspec_php::native::{self, Param};
use speedyspec_php::{BootOptions, NativeArea, Php};

fn list(args: &[Value]) -> Value {
    Value::Array(
        args.iter()
            .cloned()
            .enumerate()
            .map(|(i, v)| (Key::Int(i as i64), v))
            .collect(),
    )
}

fn textdomain_params() -> [Param; 3] {
    [
        Param::required("domain"),
        Param::optional("deprecated", "false"),
        Param::optional("plugin_rel_path", "false"),
    ]
}

struct NamedArea;

impl NativeArea for NamedArea {
    fn functions(&self) -> Vec<FunctionBuilder<'static>> {
        vec![
            native::function_with_params("ss_native_textdomain", &textdomain_params(), |args| {
                Ok(list(args))
            }),
            native::raw_function_with_params(
                "ss_native_raw_textdomain",
                &textdomain_params(),
                |args| {
                    let values = (0..args.len())
                        .map(|i| args.value(i))
                        .collect::<Result<Vec<_>, _>>()?;
                    Ok(list(&values))
                },
            ),
            native::function_with_params(
                "ss_native_sprintf",
                &[Param::required("pattern"), Param::variadic("args")],
                |args| Ok(list(args)),
            ),
            native::function_with_params(
                "ss_native_defaults",
                &[
                    Param::optional("a", "array()"),
                    Param::optional("b", "PHP_INT_MAX"),
                    Param::optional("c", "null"),
                    Param::optional("d", "'str'"),
                ],
                |args| Ok(list(args)),
            ),
            native::function("ss_native_legacy", |args| Ok(list(args))),
        ]
    }
}

const PRELOAD: &str = r#"<?php
function ss_php_textdomain( $domain, $deprecated = false, $plugin_rel_path = false ) { return func_get_args(); }
function ss_php_raw_textdomain( $domain, $deprecated = false, $plugin_rel_path = false ) { return func_get_args(); }
function ss_php_sprintf( $pattern, ...$args ) { return func_get_args(); }
function ss_php_defaults( $a = array(), $b = PHP_INT_MAX, $c = null, $d = 'str' ) { return func_get_args(); }

/** What calling `$code` with `$fn` for `FN` does: ['ok', result] or [class, message], `$fn` masked as FN. */
function ss_outcome( $code, $fn ) {
	try {
		$out = array( 'ok', eval( 'return ' . str_replace( 'FN', $fn, $code ) . ';' ) );
	} catch ( \Throwable $e ) {
		$out = array( get_class( $e ), str_replace( $fn, 'FN', $e->getMessage() ) );
	}
	return $out;
}

/** A function's parameters as reflection reports them. */
function ss_signature( $fn ) {
	$r   = new ReflectionFunction( $fn );
	$out = array( $r->getNumberOfParameters(), $r->getNumberOfRequiredParameters() );
	foreach ( $r->getParameters() as $p ) {
		$out[] = array(
			$p->getName(),
			$p->isOptional(),
			$p->isVariadic(),
			$p->isDefaultValueAvailable() ? $p->getDefaultValue() : '-',
		);
	}
	return $out;
}
"#;

/// Calls that must behave the same on the native function and its userland twin (`FN` stands for the function).
const SAME: &[(&str, &str)] = &[
    ("textdomain", "FN('x')"),
    ("textdomain", "FN('x', true, 'lang')"),
    ("textdomain", "FN('x', plugin_rel_path: 'lang')"),
    ("textdomain", "FN('x', deprecated: 'old')"),
    ("textdomain", "FN(plugin_rel_path: 'lang', domain: 'x')"),
    (
        "textdomain",
        "FN(domain: 'x', deprecated: true, plugin_rel_path: 'lang')",
    ),
    (
        "textdomain",
        "FN(...['domain' => 'x', 'plugin_rel_path' => 'lang'])",
    ),
    ("textdomain", "FN('x', ...['plugin_rel_path' => 'lang'])"),
    (
        "textdomain",
        "call_user_func_array('FN', ['domain' => 'x', 'plugin_rel_path' => 'lang'])",
    ),
    (
        "textdomain",
        "call_user_func('FN', 'x', plugin_rel_path: 'lang')",
    ),
    ("textdomain", "FN('x', false, 'lang', 'extra')"),
    ("textdomain", "FN('x', nope: 1)"),
    ("textdomain", "FN(plugin_rel_path: 'lang')"),
    ("textdomain", "FN('x', domain: 'y')"),
    ("raw_textdomain", "FN('x', plugin_rel_path: 'lang')"),
    ("raw_textdomain", "FN(plugin_rel_path: 'lang', domain: 'x')"),
    ("raw_textdomain", "FN('x', nope: 1)"),
    ("sprintf", "FN('%s')"),
    ("sprintf", "FN('%s', 'a', 'b')"),
    ("sprintf", "FN(pattern: '%s')"),
    ("defaults", "FN()"),
    ("defaults", "FN(d: 'z')"),
    ("defaults", "FN(c: 1)"),
    ("defaults", "FN(b: 2, a: [1])"),
];

/// Calls that throw on the native function, each with a part of the message: named arguments it has nowhere to
/// put. (WordPress's `wp_sprintf()` would collect `extra: 1` into `$args` with a string key, which a native handler's
/// list cannot carry.)
const THROWS: &[(&str, &str, &str)] = &[
    (
        "ss_native_legacy('x', plugin_rel_path: 'lang')",
        "Error",
        "ss_native_legacy() declares no parameter names, so it cannot take the named argument $plugin_rel_path",
    ),
    (
        "ss_native_legacy(domain: 'x')",
        "Error",
        "cannot take the named argument $domain",
    ),
    (
        "ss_native_sprintf('%s', extra: 1)",
        "Error",
        "ss_native_sprintf() cannot collect the named argument $extra into its variadic parameter",
    ),
];

fn eval(php: &Php, code: &str) -> Result<Value, String> {
    php.eval("t", code).map_err(|e| e.to_string())
}

fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn run(php: &Php) -> usize {
    let mut failed = 0;
    let mut report = |name: String, result: Result<(), String>| match result {
        Ok(()) => println!("ok: {name}"),
        Err(why) => {
            failed += 1;
            println!("FAILED: {name}: {why}");
        }
    };

    for (function, code) in SAME {
        let outcome = |prefix: &str| {
            eval(
                php,
                &format!(
                    "return ss_outcome({}, 'ss_{prefix}_{function}');",
                    quote(code)
                ),
            )
        };
        let result = match (outcome("native"), outcome("php")) {
            (Ok(native), Ok(stock)) if native == stock => Ok(()),
            (Ok(native), Ok(stock)) => Err(format!("native {native:?}, WordPress {stock:?}")),
            (native, stock) => Err(format!("native {native:?}, WordPress {stock:?}")),
        };
        report(format!("{function}: {code}"), result);
    }

    for (code, class, needle) in THROWS {
        let result = match eval(
            php,
            &format!("return ss_outcome({}, 'unused');", quote(code)),
        ) {
            Ok(Value::Array(items))
                if matches!(&items[..], [(_, Value::Str(c)), (_, Value::Str(m))]
                    if c == class && m.contains(needle)) =>
            {
                Ok(())
            }
            other => Err(format!("expected {class} with {needle:?}, got {other:?}")),
        };
        report(format!("throws: {code}"), result);
    }

    for function in ["textdomain", "raw_textdomain", "sprintf", "defaults"] {
        let signature = |prefix: &str| {
            eval(
                php,
                &format!("return ss_signature('ss_{prefix}_{function}');"),
            )
        };
        let result = match (signature("native"), signature("php")) {
            (Ok(native), Ok(stock)) if native == stock => Ok(()),
            (native, stock) => Err(format!("native {native:?}, WordPress {stock:?}")),
        };
        report(format!("reflection: {function}"), result);
    }

    // Positional calls to a function declaring no names still see every argument.
    report(
        "legacy positional".to_owned(),
        match eval(php, "return ss_native_legacy('x', false, 'lang');") {
            Ok(v)
                if v == list(&[
                    Value::Str("x".into()),
                    Value::Bool(false),
                    Value::Str("lang".into()),
                ]) =>
            {
                Ok(())
            }
            other => Err(format!("got {other:?}")),
        },
    );
    failed
}

fn main() -> ExitCode {
    let php = match Php::boot(BootOptions {
        hooks: Rc::new(MemoryHooks::new()),
        preload: &[("preload", PRELOAD)],
        areas: vec![Rc::new(NamedArea)],
        strip_native_under: vec![],
    }) {
        Ok(php) => php,
        Err(err) => {
            println!("FAILED: boot: {err}");
            return ExitCode::FAILURE;
        }
    };
    let failed = run(&php);
    drop(php);
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
