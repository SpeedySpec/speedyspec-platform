//! The checks every [`Plugins`] implementation passes on its read side, so the native port and its fakes answer
//! alike (feature `conformance`).

use crate::{PluginData, Plugins};

fn ensure(check: &str, ok: bool, detail: impl FnOnce() -> String) {
    assert!(ok, "plugins read check `{check}` failed: {}", detail());
}

fn plugin(file: &str, name: &str) -> PluginData {
    PluginData {
        file: file.to_owned(),
        name: name.to_owned(),
        version: "1.0".to_owned(),
        ..PluginData::default()
    }
}

/// Runs the read checks (`get_plugins()`, `validate_plugin()`, `is_plugin_active()`) against the implementations
/// `make` builds. `make` installs the plugins it is given (each with a `Name` header) and nothing else, and makes
/// active the paths it is given (the `active_plugins` option).
pub fn plugins_read_suite(make: &dyn Fn(Vec<PluginData>, Vec<String>) -> Box<dyn Plugins>) {
    let seed = vec![
        plugin("plugin-10/plugin-10.php", "plugin 10"),
        plugin("akismet/akismet.php", "Akismet Anti-spam"),
        plugin("hello.php", "Hello Dolly"),
        plugin("akismet/extra.php", "Akismet Extra"),
        plugin("plugin-2/plugin-2.php", "Plugin 2"),
    ];
    let plugins = make(seed, vec!["akismet/akismet.php".to_owned()]);

    // get_plugins(): every plugin, sorted by _sort_uname_callback (strnatcasecmp on Name).
    let all = plugins.all();
    let names: Vec<&str> = all.iter().map(|p| p.name.as_str()).collect();
    ensure(
        "all() sorted by name, naturally and case-insensitively",
        names
            == [
                "Akismet Anti-spam",
                "Akismet Extra",
                "Hello Dolly",
                "Plugin 2",
                "plugin 10",
            ],
        || format!("{names:?}"),
    );
    let files: Vec<&str> = all.iter().map(|p| p.file.as_str()).collect();
    ensure(
        "all() keyed by path under the plugins directory",
        files
            == [
                "akismet/akismet.php",
                "akismet/extra.php",
                "hello.php",
                "plugin-2/plugin-2.php",
                "plugin-10/plugin-10.php",
            ],
        || format!("{files:?}"),
    );

    // get_plugins( '/akismet' ): keyed relative to that folder.
    let inside = plugins.in_folder("akismet");
    let keys: Vec<&str> = inside.iter().map(|p| p.file.as_str()).collect();
    ensure(
        "in_folder() keyed relative to the folder",
        keys == ["akismet.php", "extra.php"],
        || format!("{keys:?}"),
    );

    // validate_plugin().
    let code = |file: &str| plugins.validate(file).err().map(|e| e.code);
    ensure(
        "validate() refuses traversal",
        code("../x.php").as_deref() == Some("plugin_invalid"),
        || format!("{:?}", code("../x.php")),
    );
    ensure(
        "validate() refuses a missing file",
        code("missing/missing.php").as_deref() == Some("plugin_not_found"),
        || format!("{:?}", code("missing/missing.php")),
    );
    let akismet = plugins.validate("akismet/akismet.php");
    ensure(
        "validate() accepts an installed plugin",
        akismet.is_ok(),
        || format!("{akismet:?}"),
    );
    let hello = plugins.validate("hello.php");
    ensure(
        "validate() accepts a single-file plugin",
        hello.is_ok(),
        || format!("{hello:?}"),
    );
    let (Ok(akismet), Ok(hello)) = (akismet, hello) else {
        return;
    };
    ensure(
        "validated path kept",
        akismet.as_str() == "akismet/akismet.php",
        || akismet.as_str().to_owned(),
    );

    // get_plugin_data().
    let data = plugins.data(&akismet);
    ensure(
        "data() reads the plugin's header",
        data.name == "Akismet Anti-spam" && data.version == "1.0",
        || format!("{data:?}"),
    );

    // is_plugin_active().
    ensure(
        "is_active() true for a listed plugin",
        plugins.is_active(&akismet),
        || "akismet/akismet.php inactive".to_owned(),
    );
    ensure(
        "is_active() false for an unlisted plugin",
        !plugins.is_active(&hello),
        || "hello.php active".to_owned(),
    );
}
