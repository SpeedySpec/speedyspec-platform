//! An area whose `register_classes` fails fails the module's MINIT, and the boot fails with it instead of booting
//! without the class, the areas' classes or the declaration stripping. PHP answers a failed MINIT by stopping the
//! process ("Unable to start speedyspec_wordpress module"), so `Php::boot` never returns; the test boots in a child
//! process (this binary run again) and checks that it died and why.
//!
//! PHP boots once per process, so this file has its own `main()` (`harness = false`).

use std::process::{Command, ExitCode};
use std::rc::Rc;

use speedyspec_hooks_memory::MemoryHooks;
use speedyspec_php::{BootOptions, NativeArea, Php};

const CHILD: &str = "SPEEDYSPEC_MINIT_FAILURE_CHILD";

struct FailingArea;

impl NativeArea for FailingArea {
    fn register_classes(&self) -> Result<(), String> {
        Err("no room for the class".to_owned())
    }
}

fn main() -> ExitCode {
    if std::env::var_os(CHILD).is_some() {
        let booted = Php::boot(BootOptions {
            hooks: Rc::new(MemoryHooks::new()),
            preload: &[],
            areas: vec![Rc::new(FailingArea)],
            strip_native_under: Vec::new(),
        });
        // Reaching here means the failed MINIT was taken as success.
        return match booted {
            Ok(_) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(3),
        };
    }
    let exe = std::env::current_exe().expect("the test binary");
    let output = Command::new(exe)
        .env(CHILD, "1")
        .output()
        .expect("the child process");
    let stderr = String::from_utf8_lossy(&output.stderr);
    // Not 0 (booted) or 3 (`Php::boot` returned Err): PHP stopped the process itself.
    if !matches!(output.status.code(), Some(0 | 3))
        && !output.status.success()
        && stderr.contains("no room for the class")
        && stderr.contains("Unable to start speedyspec_wordpress module")
    {
        println!("ok: failed_minit_fails_the_boot");
        ExitCode::SUCCESS
    } else {
        println!(
            "FAILED: failed_minit_fails_the_boot: status {:?}, stderr: {stderr}",
            output.status
        );
        ExitCode::FAILURE
    }
}
