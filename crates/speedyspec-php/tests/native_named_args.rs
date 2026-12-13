//! Probe: what a native function declared through `native::function` receives for named arguments.

use std::process::ExitCode;
use std::rc::Rc;

use speedyspec_hooks::{Key, Value};
use speedyspec_hooks_memory::MemoryHooks;
use speedyspec_php::ext_php_rs::builders::FunctionBuilder;
use speedyspec_php::{BootOptions, NativeArea, Php, native};

struct ProbeArea;

impl NativeArea for ProbeArea {
    fn functions(&self) -> Vec<FunctionBuilder<'static>> {
        vec![native::function("ss_probe", |args| Ok(list(args)))]
    }
}

fn list(args: &[Value]) -> Value {
    Value::Array(args.iter().cloned().enumerate().map(|(i, v)| (Key::Int(i as i64), v)).collect())
}

fn main() -> ExitCode {
    let php = Php::boot(BootOptions {
        hooks: Rc::new(MemoryHooks::new()),
        preload: &[],
        areas: vec![Rc::new(ProbeArea)],
        strip_native_under: vec![],
    })
    .expect("boot");
    for code in [
        "return ss_probe('x', plugin_rel_path: 'lang');",
        "return ss_probe(domain: 'x', plugin_rel_path: 'lang');",
        "return (new ReflectionFunction('ss_probe'))->getNumberOfParameters();",
    ] {
        println!("{code} => {:?}", php.eval("t", code));
    }
    ExitCode::SUCCESS
}
