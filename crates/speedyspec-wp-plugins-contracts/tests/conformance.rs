//! The read suite passes over the in-memory fake. Run with `--features conformance,testing`.
#![cfg(all(feature = "conformance", feature = "testing"))]

use speedyspec_wp_plugins_contracts::Plugins;
use speedyspec_wp_plugins_contracts::conformance::plugins_read_suite;
use speedyspec_wp_plugins_contracts::testing::FakePlugins;

#[test]
fn the_fake_passes_the_read_suite() {
    plugins_read_suite(&|plugins, active| -> Box<dyn Plugins> {
        Box::new(FakePlugins::new(plugins, active))
    });
}
