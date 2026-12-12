//! In-memory fakes of every plugin trait and port, for tests (feature `testing`).
//!
//! Each fake is built from plain lists and records what it was asked to do in public fields, so a test can arrange
//! WordPress's state and then check what the code under test did.

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;

use speedyspec_php_serialize::PhpValue;
use speedyspec_wp_filesystem_contracts::Resolved;

use crate::{
    CodeFailure, DeleteOutcome, Dependency, Dirs, Dropin, LegacyPluginDeletion, PausedPlugins,
    PluginCatalog, PluginCode, PluginData, PluginDependencies, PluginEnvironment, PluginError,
    PluginFile, PluginState, PluginTextDomains, Plugins,
};

/// `_wp_get_plugin_file_editable_extensions()`'s default list, before its filter.
const EDITABLE_EXTENSIONS: [&str; 10] = [
    "php", "txt", "text", "js", "css", "html", "htm", "xml", "inc", "include",
];

fn error(code: &str, message: &str) -> PluginError {
    PluginError {
        code: code.to_owned(),
        message: message.to_owned(),
        data: PhpValue::Null,
    }
}

/// `strnatcasecmp()`, close enough for a fake: digit runs compare by value, everything else by lowercase character.
fn natural_case_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let run = |chars: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                    let mut digits = String::new();
                    while let Some(c) = chars.next_if(char::is_ascii_digit) {
                        digits.push(c);
                    }
                    digits.trim_start_matches('0').to_owned()
                };
                let (x, y) = (run(&mut a), run(&mut b));
                let order = x.len().cmp(&y.len()).then_with(|| x.cmp(&y));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = x.to_lowercase().cmp(y.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

fn sorted(mut plugins: Vec<PluginData>) -> Vec<PluginData> {
    plugins.sort_by(|a, b| natural_case_cmp(&a.name, &b.name));
    plugins
}

/// A fake [`Plugins`] over a list of plugins and the active list.
///
/// `validate` refuses paths with `..` or a drive letter (`plugin_invalid`), paths not in the list
/// (`plugin_not_found`) and plugins with an empty name (`no_plugin_header`). `activate`, `deactivate` and `delete`
/// change the lists.
#[derive(Debug, Default)]
pub struct FakePlugins {
    /// The installed plugins, keyed by [`PluginData::file`].
    pub plugins: RefCell<Vec<PluginData>>,
    /// The `active_plugins` option.
    pub active: RefCell<Vec<String>>,
    /// The keys of the `active_sitewide_plugins` site option.
    pub network_active: RefCell<Vec<String>>,
    /// The `clear_update_cache` argument of each [`Plugins::clean_cache`] call.
    pub cache_cleans: RefCell<Vec<bool>>,
}

impl FakePlugins {
    /// The plugins installed, and the paths in the `active_plugins` option.
    #[must_use]
    pub fn new(plugins: Vec<PluginData>, active: Vec<String>) -> Self {
        Self {
            plugins: RefCell::new(plugins),
            active: RefCell::new(active),
            ..Self::default()
        }
    }

    fn find(&self, file: &str) -> Option<PluginData> {
        self.plugins
            .borrow()
            .iter()
            .find(|p| p.file == file)
            .cloned()
    }
}

impl Plugins for FakePlugins {
    fn all(&self) -> Vec<PluginData> {
        sorted(self.plugins.borrow().clone())
    }

    fn in_folder(&self, folder: &str) -> Vec<PluginData> {
        let prefix = format!("{}/", folder.trim_matches('/'));
        let inside = self
            .plugins
            .borrow()
            .iter()
            .filter_map(|p| {
                let rest = p.file.strip_prefix(&prefix)?;
                (rest.matches('/').count() <= 1).then(|| PluginData {
                    file: rest.to_owned(),
                    ..p.clone()
                })
            })
            .collect();
        sorted(inside)
    }

    fn data(&self, file: &PluginFile) -> PluginData {
        self.find(file.as_str()).unwrap_or_else(|| PluginData {
            file: file.as_str().to_owned(),
            ..PluginData::default()
        })
    }

    fn validate(&self, file: &str) -> Result<PluginFile, PluginError> {
        if file.contains("..") || file.get(1..2) == Some(":") {
            return Err(error("plugin_invalid", "Invalid plugin path."));
        }
        match self.find(file) {
            None => Err(error("plugin_not_found", "Plugin file does not exist.")),
            Some(plugin) if plugin.name.is_empty() => Err(error(
                "no_plugin_header",
                "The plugin does not have a valid header.",
            )),
            Some(_) => Ok(PluginFile::for_tests(file)),
        }
    }

    fn is_active(&self, file: &PluginFile) -> bool {
        self.active.borrow().iter().any(|f| f == file.as_str()) || self.is_active_for_network(file)
    }

    fn is_active_for_network(&self, file: &PluginFile) -> bool {
        self.network_active
            .borrow()
            .iter()
            .any(|f| f == file.as_str())
    }

    fn is_network_only(&self, file: &PluginFile) -> bool {
        self.data(file).network
    }

    fn activate(&self, file: &PluginFile, network_wide: bool) -> Result<(), PluginError> {
        let list = if network_wide {
            &self.network_active
        } else {
            &self.active
        };
        let mut list = list.borrow_mut();
        if !list.iter().any(|f| f == file.as_str()) {
            list.push(file.as_str().to_owned());
            list.sort();
        }
        Ok(())
    }

    fn deactivate(&self, files: &[PluginFile], network_wide: Option<bool>) {
        let remove = |list: &RefCell<Vec<String>>| {
            list.borrow_mut()
                .retain(|f| !files.iter().any(|file| file.as_str() == f));
        };
        if network_wide != Some(false) {
            remove(&self.network_active);
        }
        if network_wide != Some(true) {
            remove(&self.active);
        }
    }

    fn resume(&self, _file: &PluginFile) -> Result<(), PluginError> {
        Ok(())
    }

    fn delete(&self, files: &[PluginFile], _credentials: &Resolved) -> DeleteOutcome {
        self.plugins
            .borrow_mut()
            .retain(|p| !files.iter().any(|file| file.as_str() == p.file));
        DeleteOutcome::Deleted
    }

    fn clean_cache(&self, clear_update_cache: bool) {
        self.cache_cleans.borrow_mut().push(clear_update_cache);
    }

    fn files(&self, plugin: &PluginFile) -> Vec<String> {
        match plugin.as_str().split_once('/') {
            None => vec![plugin.as_str().to_owned()],
            Some((folder, _)) => {
                let prefix = format!("{folder}/");
                self.plugins
                    .borrow()
                    .iter()
                    .filter(|p| p.file.starts_with(&prefix))
                    .map(|p| p.file.clone())
                    .collect()
            }
        }
    }

    fn editable_extensions(&self, _plugin: &PluginFile) -> Vec<String> {
        EDITABLE_EXTENSIONS.iter().map(|&e| e.to_owned()).collect()
    }
}

/// A fake [`PluginCatalog`] answering its lists as given, or failing when a test sets an error.
#[derive(Debug, Clone, Default)]
pub struct FakeCatalog {
    /// What [`PluginCatalog::must_use`] answers.
    pub must_use: Vec<PluginData>,
    /// What [`PluginCatalog::dropins`] answers.
    pub dropins: Vec<PluginData>,
    /// What [`PluginCatalog::dropin_table`] answers.
    pub dropin_table: Vec<Dropin>,
    /// The error [`PluginCatalog::must_use`] answers instead of its list; `None` answers the list.
    pub must_use_error: Option<PluginError>,
    /// The error [`PluginCatalog::dropins`] answers instead of its list; `None` answers the list.
    pub dropins_error: Option<PluginError>,
}

impl PluginCatalog for FakeCatalog {
    fn must_use(&self) -> Result<Vec<PluginData>, PluginError> {
        match &self.must_use_error {
            Some(e) => Err(e.clone()),
            None => Ok(self.must_use.clone()),
        }
    }

    fn dropins(&self) -> Result<Vec<PluginData>, PluginError> {
        match &self.dropins_error {
            Some(e) => Err(e.clone()),
            None => Ok(self.dropins.clone()),
        }
    }

    fn dropin_table(&self) -> Vec<Dropin> {
        self.dropin_table.clone()
    }
}

/// A fake [`PluginState`] over lists of errors and paused plugins.
///
/// `is_paused` and `error` read `paused` by slug as WordPress does; `is_paused` also needs the path in `active`.
#[derive(Debug, Clone, Default)]
pub struct FakeState {
    /// The error [`PluginState::validate_requirements`] answers for a path; any other path meets its requirements.
    pub requirement_errors: Vec<(String, PluginError)>,
    /// What [`PluginState::validate_active`] answers.
    pub invalid_active: Vec<(String, PluginError)>,
    /// The error [`PluginState::validate_active`] answers instead of its list; `None` answers the list.
    pub validate_active_error: Option<PluginError>,
    /// The error [`PluginState::is_paused`] answers instead of its answer; `None` answers it.
    pub is_paused_error: Option<PluginError>,
    /// The active plugins' paths.
    pub active: Vec<String>,
    /// The `_paused_plugins` global, by slug.
    pub paused: Vec<(String, PhpValue)>,
}

fn slug_of(file: &str) -> &str {
    file.split('/').next().unwrap_or(file)
}

impl PluginState for FakeState {
    fn validate_requirements(&self, file: &PluginFile) -> Result<(), PluginError> {
        match self
            .requirement_errors
            .iter()
            .find(|(f, _)| f == file.as_str())
        {
            Some((_, e)) => Err(e.clone()),
            None => Ok(()),
        }
    }

    fn validate_active(&self) -> Result<Vec<(String, PluginError)>, PluginError> {
        match &self.validate_active_error {
            Some(e) => Err(e.clone()),
            None => Ok(self.invalid_active.clone()),
        }
    }

    fn is_paused(&self, file: &str) -> Result<bool, PluginError> {
        match &self.is_paused_error {
            Some(e) => Err(e.clone()),
            None => Ok(self.active.iter().any(|f| f == file) && self.error(file).is_some()),
        }
    }

    fn error(&self, file: &str) -> Option<PhpValue> {
        let slug = slug_of(file);
        self.paused
            .iter()
            .find(|(s, _)| s == slug)
            .map(|(_, e)| e.clone())
    }
}

/// A fake [`PluginCode`] that records each call in `calls` (`start_capture`, `finish_capture`, `discard_capture`, `scrape:{file}`,
/// `fire:{hook}`) and fails where told to.
#[derive(Debug, Default)]
pub struct FakePluginCode {
    /// What the plugin "prints": [`PluginCode::finish_capture`] answers it and empties it;
    /// [`PluginCode::discard_capture`] empties it.
    pub output: RefCell<Vec<u8>>,
    /// The failure [`PluginCode::scrape`] answers for a path.
    pub scrape_failures: Vec<(String, CodeFailure)>,
    /// The failure [`PluginCode::fire`] answers for a hook name.
    pub fire_failures: Vec<(String, CodeFailure)>,
    /// Every call, in order.
    pub calls: RefCell<Vec<String>>,
    /// The arguments of each [`PluginCode::fire`] call, by hook name.
    pub fired: RefCell<Vec<(String, Vec<PhpValue>)>>,
}

impl PluginCode for FakePluginCode {
    fn start_capture(&self) {
        self.calls.borrow_mut().push("start_capture".to_owned());
    }

    fn finish_capture(&self) -> Vec<u8> {
        self.calls.borrow_mut().push("finish_capture".to_owned());
        self.output.take()
    }

    fn discard_capture(&self) {
        self.calls.borrow_mut().push("discard_capture".to_owned());
        self.output.borrow_mut().clear();
    }

    fn scrape(&self, file: &PluginFile) -> Result<(), CodeFailure> {
        self.calls
            .borrow_mut()
            .push(format!("scrape:{}", file.as_str()));
        match self
            .scrape_failures
            .iter()
            .find(|(f, _)| f == file.as_str())
        {
            Some((_, failure)) => Err(failure.clone()),
            None => Ok(()),
        }
    }

    fn fire(&self, hook: &str, args: Vec<PhpValue>) -> Result<(), CodeFailure> {
        self.calls.borrow_mut().push(format!("fire:{hook}"));
        self.fired.borrow_mut().push((hook.to_owned(), args));
        match self.fire_failures.iter().find(|(h, _)| h == hook) {
            Some((_, failure)) => Err(failure.clone()),
            None => Ok(()),
        }
    }
}

/// A fake [`PluginEnvironment`] answering its fields, translating nothing, and recording what it was told to do.
#[derive(Debug, Default)]
pub struct FakeEnvironment {
    /// What [`PluginEnvironment::dirs`] answers.
    pub dirs: Dirs,
    /// What [`PluginEnvironment::is_multisite`] answers.
    pub multisite: bool,
    /// What [`PluginEnvironment::can_manage_network_plugins`] answers.
    pub can_manage_network_plugins: bool,
    /// What [`PluginEnvironment::wp_version`] answers.
    pub wp_version: String,
    /// What [`PluginEnvironment::bloginfo_version`] answers; `None` answers `wp_version`.
    pub bloginfo_version: Option<String>,
    /// What [`PluginEnvironment::php_version`] answers.
    pub php_version: String,
    /// What [`PluginEnvironment::now`] answers.
    pub now: i64,
    /// What [`PluginEnvironment::update_php_url`] answers.
    pub update_php_url: String,
    /// What [`PluginEnvironment::update_php_annotation`] answers.
    pub update_php_annotation: Option<String>,
    /// What [`PluginEnvironment::plugins_admin_url`] answers.
    pub plugins_admin_url: String,
    /// What [`PluginEnvironment::network_plugins_admin_url`] answers.
    pub network_plugins_admin_url: String,
    /// What [`PluginEnvironment::list_item_separator`] answers.
    pub list_item_separator: String,
    /// Each [`PluginEnvironment::redirect_on_error`] call's redirect and nonce action.
    pub redirects: RefCell<Vec<(String, String)>>,
    /// Whether [`PluginEnvironment::mark_network_request`] was called.
    pub network_request: Cell<bool>,
    /// How many times [`PluginEnvironment::clear_update_cache`] was called.
    pub update_cache_clears: Cell<u32>,
}

impl PluginEnvironment for FakeEnvironment {
    fn dirs(&self) -> Dirs {
        self.dirs.clone()
    }

    fn is_multisite(&self) -> bool {
        self.multisite
    }

    fn can_manage_network_plugins(&self) -> bool {
        self.can_manage_network_plugins
    }

    fn wp_version(&self) -> String {
        self.wp_version.clone()
    }

    fn bloginfo_version(&self) -> String {
        self.bloginfo_version
            .clone()
            .unwrap_or_else(|| self.wp_version.clone())
    }

    fn php_version(&self) -> String {
        self.php_version.clone()
    }

    fn redirect_on_error(&self, redirect: &str, nonce_action: &str) {
        self.redirects
            .borrow_mut()
            .push((redirect.to_owned(), nonce_action.to_owned()));
    }

    fn mark_network_request(&self) {
        self.network_request.set(true);
    }

    fn now(&self) -> i64 {
        self.now
    }

    fn translate(&self, text: &str, _domain: &str) -> String {
        text.to_owned()
    }

    fn translate_with_context(&self, text: &str, _context: &str, _domain: &str) -> String {
        text.to_owned()
    }

    fn translate_plural(&self, single: &str, plural: &str, n: i64, _domain: &str) -> String {
        if n == 1 { single } else { plural }.to_owned()
    }

    fn esc_url(&self, url: &str) -> String {
        url.to_owned()
    }

    fn texturize(&self, text: &str) -> String {
        text.to_owned()
    }

    fn clear_update_cache(&self) {
        self.update_cache_clears
            .set(self.update_cache_clears.get() + 1);
    }

    fn update_php_url(&self) -> String {
        self.update_php_url.clone()
    }

    fn update_php_annotation(&self) -> Option<String> {
        self.update_php_annotation.clone()
    }

    fn plugins_admin_url(&self) -> String {
        self.plugins_admin_url.clone()
    }

    fn network_plugins_admin_url(&self) -> String {
        self.network_plugins_admin_url.clone()
    }

    fn list_item_separator(&self) -> String {
        self.list_item_separator.clone()
    }
}

/// A fake [`PausedPlugins`]: `delete` removes the slug's entry in recovery mode, as WordPress's storage does.
#[derive(Debug, Default)]
pub struct FakePausedPlugins {
    /// What [`PausedPlugins::is_recovery_mode`] answers.
    pub recovery_mode: bool,
    /// The `_paused_plugins` global, by slug; `None` when it isn't set.
    pub paused: RefCell<Option<Vec<(String, PhpValue)>>>,
    /// The error [`PausedPlugins::delete`] answers instead of its answer; `None` answers it.
    pub delete_error: Option<PluginError>,
}

impl PausedPlugins for FakePausedPlugins {
    fn is_recovery_mode(&self) -> bool {
        self.recovery_mode
    }

    fn paused(&self) -> Option<Vec<(String, PhpValue)>> {
        self.paused.borrow().clone()
    }

    fn delete(&self, extension: &str) -> Result<bool, PluginError> {
        if let Some(e) = &self.delete_error {
            return Err(e.clone());
        }
        if !self.recovery_mode {
            return Ok(false);
        }
        if let Some(paused) = self.paused.borrow_mut().as_mut() {
            paused.retain(|(slug, _)| slug != extension);
        }
        Ok(true)
    }
}

/// One unmet dependency: slug, name and why.
type Unmet = (String, String, Dependency);

/// A fake [`PluginDependencies`] answering each path's unmet dependencies as given.
#[derive(Debug, Clone, Default)]
pub struct FakeDependencies {
    /// Each plugin path's unmet dependencies: slug, name and why.
    pub unmet: Vec<(String, Vec<Unmet>)>,
    /// The error [`PluginDependencies::unmet`] answers instead of its list; `None` answers the list.
    pub unmet_error: Option<PluginError>,
}

impl PluginDependencies for FakeDependencies {
    fn unmet(&self, file: &PluginFile) -> Result<Vec<(String, String, Dependency)>, PluginError> {
        if let Some(e) = &self.unmet_error {
            return Err(e.clone());
        }
        Ok(self
            .unmet
            .iter()
            .find(|(f, _)| f == file.as_str())
            .map(|(_, unmet)| unmet.clone())
            .unwrap_or_default())
    }
}

/// A fake [`PluginTextDomains`] recording each call's domain, plugin path and domain path.
#[derive(Debug, Default)]
pub struct FakeTextDomains {
    /// Each [`PluginTextDomains::ensure_loaded`] call.
    pub loaded: RefCell<Vec<(String, String, String)>>,
}

impl PluginTextDomains for FakeTextDomains {
    fn ensure_loaded(&self, domain: &str, file: &PluginFile, domain_path: &str) {
        self.loaded.borrow_mut().push((
            domain.to_owned(),
            file.as_str().to_owned(),
            domain_path.to_owned(),
        ));
    }
}

/// A fake [`LegacyPluginDeletion`] answering `outcome` and recording the paths it was asked to delete.
#[derive(Debug)]
pub struct FakeLegacyDeletion {
    /// What [`LegacyPluginDeletion::delete`] answers.
    pub outcome: DeleteOutcome,
    /// The paths of each call.
    pub deleted: RefCell<Vec<Vec<String>>>,
}

impl Default for FakeLegacyDeletion {
    fn default() -> Self {
        Self {
            outcome: DeleteOutcome::Deleted,
            deleted: RefCell::default(),
        }
    }
}

impl LegacyPluginDeletion for FakeLegacyDeletion {
    fn delete(&self, files: &[PluginFile], _credentials: &Resolved) -> DeleteOutcome {
        self.deleted
            .borrow_mut()
            .push(files.iter().map(|f| f.as_str().to_owned()).collect());
        self.outcome.clone()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bloginfo_version_defaults_to_wp_version_and_can_differ() {
        let mut env = FakeEnvironment {
            wp_version: "7.0".into(),
            ..Default::default()
        };
        assert_eq!(env.bloginfo_version(), "7.0");
        env.bloginfo_version = Some("6.9".into());
        assert_eq!(env.bloginfo_version(), "6.9");
        assert_eq!(env.wp_version(), "7.0");
    }

    use std::cmp::Ordering;
    use std::rc::Rc;

    use super::*;
    use crate::{CodeFailureKind, keys};

    #[test]
    fn fake_environment_esc_url_and_texturize_are_identity_by_default() {
        let environment = FakeEnvironment::default();
        assert_eq!(
            environment.esc_url("http://example.com/?a=1&b=2"),
            "http://example.com/?a=1&b=2"
        );
        assert_eq!(
            environment.texturize("\"Quoted\" -- text..."),
            "\"Quoted\" -- text..."
        );
    }

    #[test]
    fn fake_catalog_answers_its_lists_or_the_set_failure() {
        let ok = FakeCatalog::default();
        assert_eq!(ok.must_use(), Ok(vec![]));
        assert_eq!(ok.dropins(), Ok(vec![]));

        let thrown = error(crate::PHP_EXCEPTION_CODE, "boom");
        let failing = FakeCatalog {
            must_use_error: Some(thrown.clone()),
            ..FakeCatalog::default()
        };
        assert_eq!(failing.must_use(), Err(thrown.clone()));
        assert_eq!(failing.dropins(), Ok(vec![]));

        let failing = FakeCatalog {
            dropins_error: Some(thrown.clone()),
            ..FakeCatalog::default()
        };
        assert_eq!(failing.dropins(), Err(thrown));
        assert_eq!(failing.must_use(), Ok(vec![]));
    }

    #[test]
    fn every_port_is_object_safe_and_keyed() {
        let _: Rc<dyn PluginCatalog> = Rc::new(FakeCatalog::default());
        let _: Rc<dyn PluginState> = Rc::new(FakeState::default());
        let _: Rc<dyn PluginEnvironment> = Rc::new(FakeEnvironment::default());
        let _: Rc<dyn PausedPlugins> = Rc::new(FakePausedPlugins::default());
        let _: Rc<dyn PluginDependencies> = Rc::new(FakeDependencies::default());
        let _: Rc<dyn PluginTextDomains> = Rc::new(FakeTextDomains::default());
        let _: Rc<dyn LegacyPluginDeletion> = Rc::new(FakeLegacyDeletion::default());

        let failure = CodeFailure {
            kind: CodeFailureKind::Exception,
            message: "boom".to_owned(),
            exception: Some(Rc::new(7_i32)),
        };
        let code: Rc<dyn PluginCode> = Rc::new(FakePluginCode {
            scrape_failures: vec![("bad.php".to_owned(), failure)],
            ..FakePluginCode::default()
        });
        code.start_capture();
        let failed = code.scrape(&PluginFile::for_tests("bad.php")).unwrap_err();
        assert_eq!(failed.kind, CodeFailureKind::Exception);
        let thrown = failed.exception.expect("thrown object kept");
        assert_eq!(thrown.downcast_ref::<i32>(), Some(&7));
        assert!(code.finish_capture().is_empty());

        assert_eq!(keys::PLUGIN_CODE, "SpeedySpec\\WpPlugins\\PluginCode");
        let all = [
            keys::PLUGINS,
            keys::PLUGIN_CATALOG,
            keys::PLUGIN_STATE,
            keys::PLUGIN_CODE,
            keys::PLUGIN_ENVIRONMENT,
            keys::PAUSED_PLUGINS,
            keys::PLUGIN_DEPENDENCIES,
            keys::PLUGIN_TEXT_DOMAINS,
            keys::LEGACY_PLUGIN_DELETION,
        ];
        for (i, key) in all.iter().enumerate() {
            assert!(key.starts_with("SpeedySpec\\WpPlugins\\"), "{key}");
            assert!(!all[..i].contains(key), "duplicate key {key}");
        }
        assert_eq!(crate::PHP_ERROR_CODE, "ss_admin_php_error");
        assert_eq!(crate::PHP_EXCEPTION_CODE, "ss_admin_php_exception");
    }

    #[test]
    fn paused_plugins_read_by_slug() {
        let state = FakeState {
            active: vec!["akismet/akismet.php".to_owned()],
            paused: vec![("akismet".to_owned(), PhpValue::Int(1))],
            ..FakeState::default()
        };
        assert_eq!(state.is_paused("akismet/akismet.php"), Ok(true));
        assert_eq!(state.is_paused("akismet/extra.php"), Ok(false));
        assert_eq!(state.error("akismet/extra.php"), Some(PhpValue::Int(1)));
        assert_eq!(state.error("hello.php"), None);
    }

    #[test]
    fn fake_state_answers_ok_or_the_set_failure() {
        let ok = FakeState::default();
        assert_eq!(ok.validate_active(), Ok(vec![]));
        assert_eq!(ok.is_paused("a/a.php"), Ok(false));

        let thrown = error(crate::PHP_ERROR_CODE, "boom");
        let failing = FakeState {
            validate_active_error: Some(thrown.clone()),
            ..FakeState::default()
        };
        assert_eq!(failing.validate_active(), Err(thrown.clone()));
        assert_eq!(failing.is_paused("a/a.php"), Ok(false));

        let failing = FakeState {
            is_paused_error: Some(thrown.clone()),
            ..FakeState::default()
        };
        assert_eq!(failing.is_paused("a/a.php"), Err(thrown));
        assert_eq!(failing.validate_active(), Ok(vec![]));
    }

    #[test]
    fn fake_paused_plugins_answers_ok_or_the_set_failure() {
        let ok = FakePausedPlugins {
            recovery_mode: true,
            paused: RefCell::new(Some(vec![("a".to_owned(), PhpValue::Int(1))])),
            ..FakePausedPlugins::default()
        };
        assert_eq!(ok.paused().map(|p| p.len()), Some(1));
        assert_eq!(ok.delete("a"), Ok(true));
        assert_eq!(ok.paused().map(|p| p.len()), Some(0));

        let thrown = error(crate::PHP_EXCEPTION_CODE, "boom");
        let failing = FakePausedPlugins {
            delete_error: Some(thrown.clone()),
            ..FakePausedPlugins::default()
        };
        assert_eq!(failing.delete("a"), Err(thrown));
        assert_eq!(failing.paused(), None);
    }

    #[test]
    fn fake_dependencies_answers_ok_or_the_set_failure() {
        let file = PluginFile::for_tests("a/a.php");
        let unmet = ("dep".to_owned(), "Dep".to_owned(), Dependency::Inactive);
        let ok = FakeDependencies {
            unmet: vec![("a/a.php".to_owned(), vec![unmet.clone()])],
            ..FakeDependencies::default()
        };
        assert_eq!(ok.unmet(&file), Ok(vec![unmet]));
        assert_eq!(ok.unmet(&PluginFile::for_tests("b/b.php")), Ok(vec![]));

        let thrown = error(crate::PHP_ERROR_CODE, "boom");
        let failing = FakeDependencies {
            unmet_error: Some(thrown.clone()),
            ..FakeDependencies::default()
        };
        assert_eq!(failing.unmet(&file), Err(thrown));
    }

    #[test]
    fn fake_environment_message_accessors_answer_their_fields() {
        let environment = FakeEnvironment {
            update_php_url: "https://example.com/php".to_owned(),
            update_php_annotation: Some("note".to_owned()),
            plugins_admin_url: "https://example.com/wp-admin/plugins.php".to_owned(),
            network_plugins_admin_url: "https://example.com/wp-admin/network/plugins.php"
                .to_owned(),
            list_item_separator: ", ".to_owned(),
            ..FakeEnvironment::default()
        };
        assert_eq!(environment.update_php_url(), "https://example.com/php");
        assert_eq!(environment.update_php_annotation().as_deref(), Some("note"));
        assert_eq!(
            environment.plugins_admin_url(),
            "https://example.com/wp-admin/plugins.php"
        );
        assert_eq!(
            environment.network_plugins_admin_url(),
            "https://example.com/wp-admin/network/plugins.php"
        );
        assert_eq!(environment.list_item_separator(), ", ");

        let empty = FakeEnvironment::default();
        assert_eq!(empty.update_php_annotation(), None);
        assert_eq!(empty.update_php_url(), "");
    }

    #[test]
    fn natural_order_ignores_case_and_compares_numbers_by_value() {
        assert_eq!(natural_case_cmp("Plugin 2", "plugin 10"), Ordering::Less);
        assert_eq!(natural_case_cmp("abc", "ABC"), Ordering::Equal);
        assert_eq!(natural_case_cmp("a09", "a9"), Ordering::Equal);
        assert_eq!(natural_case_cmp("b", "A"), Ordering::Greater);
        assert_eq!(natural_case_cmp("a", "a1"), Ordering::Less);
    }

    #[test]
    fn fake_capture_returns_non_utf8_bytes_exactly() {
        let code = FakePluginCode::default();
        code.start_capture();
        *code.output.borrow_mut() = vec![0xff, 0xfe, b'a', 0x00];
        assert_eq!(code.finish_capture(), vec![0xff, 0xfe, b'a', 0x00]);
        assert!(code.output.borrow().is_empty());
    }

    #[test]
    fn fake_discard_capture_is_recorded_and_clears_output() {
        let code = FakePluginCode::default();
        code.start_capture();
        *code.output.borrow_mut() = b"noise".to_vec();
        code.discard_capture();
        assert!(code.output.borrow().is_empty());
        assert!(code.finish_capture().is_empty());
        assert_eq!(
            *code.calls.borrow(),
            vec!["start_capture", "discard_capture", "finish_capture"]
        );
    }
}
