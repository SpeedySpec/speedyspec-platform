//! Stripping is refused with `opcache.file_cache`: the file cache is shared across processes, which may strip against
//! different name sets, so a stripped script cached by one would be served to another.
//!
//! PHP boots once per process, so this file has its own `main()` (`harness = false`).

use std::process::ExitCode;
use std::rc::Rc;

use speedyspec_hooks_memory::MemoryHooks;
use speedyspec_php::{BootOptions, Php, PhpError, set_ini};

fn main() -> ExitCode {
    let temp = tempfile::tempdir().expect("a temp dir");
    let cache = temp.path().join("opcache");
    std::fs::create_dir_all(&cache).expect("the cache dir");
    set_ini(&[(
        "opcache.file_cache".to_owned(),
        cache.to_string_lossy().into_owned(),
    )])
    .expect("the INI settings");
    let booted = Php::boot(BootOptions {
        hooks: Rc::new(MemoryHooks::new()),
        preload: &[],
        areas: Vec::new(),
        strip_native_under: vec![temp.path().join("root")],
    });
    match booted {
        Err(PhpError::Boot(message)) if message.contains("opcache.file_cache") => {
            println!("ok: boot_refused_with_file_cache_and_roots");
            ExitCode::SUCCESS
        }
        Err(other) => {
            println!("FAILED: boot_refused_with_file_cache_and_roots: {other}");
            ExitCode::FAILURE
        }
        Ok(_) => {
            println!("FAILED: boot_refused_with_file_cache_and_roots: PHP booted");
            ExitCode::FAILURE
        }
    }
}
