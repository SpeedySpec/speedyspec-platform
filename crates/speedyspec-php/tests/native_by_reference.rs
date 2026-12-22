//! A native function's by-reference parameter behaves as a userland function's `&$param`.
//!
//! `ss_native_swap( &$target, $value )` assigns `$value` to the caller's variable and returns the old value; its
//! userland twin `ss_php_swap()` does the same in PHP. Every call runs against both, and the outcome (the result,
//! the variables after the call, or the error thrown) must match, with the function name masked.
//!
//! PHP boots once per process, so this file has its own `main()` (`harness = false`) and runs each case in order.

use std::process::ExitCode;
use std::rc::Rc;

use speedyspec_hooks::{Assigned, Value};
use speedyspec_hooks_memory::MemoryHooks;
use speedyspec_php::ext_php_rs::builders::FunctionBuilder;
use speedyspec_php::native::{self, NativeError, Param};
use speedyspec_php::{BootOptions, NativeArea, Php};

struct ByRefArea;

impl NativeArea for ByRefArea {
    fn functions(&self) -> Vec<FunctionBuilder<'static>> {
        vec![native::raw_function_with_params(
            "ss_native_swap",
            &[
                Param::required("target").by_reference(),
                Param::optional("value", "null"),
            ],
            |args| {
                let old = args.value(0)?;
                match args.reference(0).assign_through(&args.value(1)?) {
                    Assigned::Done | Assigned::NotAReference => Ok(old),
                    Assigned::Failed {
                        thrown: Some(t), ..
                    } => Err(NativeError::Rethrow(t)),
                    Assigned::Failed { message, .. } => {
                        Err(NativeError::throw("TypeError", message))
                    }
                }
            },
        )]
    }
}

const PRELOAD: &str = r#"<?php
function ss_php_swap( &$target, $value = null ) { $old = $target; $target = $value; return $old; }

class SsTyped { public int $n = 1; }

/** What running `$code` with `$fn` for `FN` does: ['ok', result] or [class, message], `$fn` masked as FN. */
function ss_outcome( $code, $fn ) {
	try {
		$out = array( 'ok', eval( str_replace( 'FN', $fn, $code ) ) );
	} catch ( \Throwable $e ) {
		$out = array( get_class( $e ), str_replace( $fn, 'FN', $e->getMessage() ) );
	}
	return $out;
}

/** A function's parameters as reflection reports them. */
function ss_signature( $fn ) {
	$out = array();
	foreach ( ( new ReflectionFunction( $fn ) )->getParameters() as $p ) {
		$out[] = array( $p->getName(), $p->isPassedByReference(), $p->isOptional() );
	}
	return $out;
}
"#;

/// Code run with `FN` standing for the function; each returns what it wants compared.
const SAME: &[&str] = &[
    "$x = 1; $old = FN($x, 2); return array($old, $x);",
    "$old = FN($undefined, 'set'); return array($old, $undefined);",
    "$a = array('k' => 1); FN($a['k'], array(1, 2)); return $a;",
    "$a = array(); FN($a['new']['deep'], 'v'); return $a;",
    "$o = new stdClass; $o->p = 'a'; FN($o->p, 'b'); return $o->p;",
    "$x = 'a'; FN(value: 'b', target: $x); return $x;",
    "$x = 'a'; $f = 'FN'; $f($x, 'b'); return $x;",
    "$f = 'FN'; return $f(1, 2);",
    "$x = 'a'; return call_user_func_array('FN', array(&$x, 'b')) . $x;",
    "$x = 'a'; FN($x); return $x;",
    "$c = function () { return 'kept'; }; $x = 1; FN($x, array('cb' => $c)); return $x['cb']();",
    "$t = new SsTyped; FN($t->n, '5'); return $t->n;",
    "$t = new SsTyped; FN($t->n, 'nope'); return $t->n;",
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

    for code in SAME {
        let outcome = |prefix: &str| {
            eval(
                php,
                &format!("return ss_outcome({}, 'ss_{prefix}_swap');", quote(code)),
            )
        };
        let result = match (outcome("native"), outcome("php")) {
            (Ok(native), Ok(stock)) if native == stock => Ok(()),
            (native, stock) => Err(format!("native {native:?}, PHP {stock:?}")),
        };
        report(code.to_string(), result);
    }

    let signature = |prefix: &str| eval(php, &format!("return ss_signature('ss_{prefix}_swap');"));
    report(
        "reflection".to_owned(),
        match (signature("native"), signature("php")) {
            (Ok(native), Ok(stock)) if native == stock => Ok(()),
            (native, stock) => Err(format!("native {native:?}, PHP {stock:?}")),
        },
    );
    failed
}

fn main() -> ExitCode {
    let php = match Php::boot(BootOptions {
        hooks: Rc::new(MemoryHooks::new()),
        preload: &[("preload", PRELOAD)],
        areas: vec![Rc::new(ByRefArea)],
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
