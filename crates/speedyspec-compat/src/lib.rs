#![doc = include_str!("../README.md")]
//!
//! ## In detail
//!
//! Recorded compatibility.
//!
//! An area's behaviour is pinned by a catalogue of scenarios (`compat/<area>/scenarios.json`, a [`Catalogue`]). The
//! recorder (`cargo run -p speedyspec-compat -- record <area> --wordpress <version>`) runs every scenario against
//! WordPress's original code, fetched from the pinned release, and writes a [`Fixture`]. The replayer, [`replay`],
//! runs the same scenarios through a [`ScenarioRunner`] (the port's side) and compares every step to the fixture,
//! exactly. A difference is a [`Mismatch`] unless `compat/<area>/breaks.json` lists that step as a documented break.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(feature = "embed")]
mod clock;
mod mirror;
mod php;
mod record;

pub use mirror::ReleaseMirror;
pub use php::{DRIVER, PhpRunner};

/// The WordPress functions the object cache calls, declared the same on both sides of `compat/object-cache`.
pub const OBJECT_CACHE_STUBS: &str = include_str!("object_cache_stubs.php");
pub use record::{
    Release, Releases, Source, area_runner, area_wordpress, pinned_wordpress, record, record_for,
    releases, wordpress_release,
};

/// A catalogue of scenarios for one area.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Catalogue {
    pub area: String,
    pub scenarios: Vec<Scenario>,
}

/// A sequence of calls, run in a fresh request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Scenario {
    pub name: String,
    /// Recorded on a multisite install, into the `-multisite` fixture, and replayed on a multisite port.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub multisite: bool,
    /// Freezes PHP's clock at this Unix time for the whole scenario (see [`Step::clock`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<i64>,
    /// Logs this user in (`wp_set_current_user`) once the area's setup has run, before the first step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<i64>,
    /// The tables every step snapshots, unless the step names its own (see [`Step::snapshot`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Vec<String>>,
    /// Whether every step reports the cron schedule, unless the step says otherwise (see [`Step::cron`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cron: Option<bool>,
    pub steps: Vec<Step>,
}

impl Scenario {
    /// Whether the scenario or one of its steps freezes the clock.
    pub fn uses_clock(&self) -> bool {
        self.clock.is_some() || self.steps.iter().any(|s| s.clock.is_some())
    }
}

/// One call: a function, `Class::method`, `$var->method` on a value kept with `as`, `new WP_Hook`, or a
/// `global:<op>` on a global. An argument is a JSON value, a callback fixture (`{ "callback": .., "with": .. }`) or a
/// kept value (`{ "var": .. }`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub call: String,
    #[serde(default)]
    pub args: Vec<Value>,
    /// Keeps the step's value under this name, for later steps.
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "as")]
    pub keep_as: Option<String>,
    /// Moves the frozen clock to this Unix time from this step on: `time()`, `microtime()`, `date()` and `gmdate()`
    /// without a timestamp, and `DateTime` "now" (so `current_time()` and `wp_date()`) answer it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock: Option<i64>,
    /// Logs this user in (`wp_set_current_user`) before the call; the user stays for later steps. The login runs
    /// inside the step, so callbacks on `set_current_user` are reported as the step's invocations, and a failure as
    /// what it returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<i64>,
    /// After the call, reports these tables' rows ([`StepResult::snapshot`]), ordered by primary key (by every column,
    /// in binary order, without one), read through a connection of the driver's own so `$wpdb` sees nothing.
    /// Overrides the scenario's `snapshot`; an empty list reports none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<Vec<String>>,
    /// After the call, reports the cron schedule ([`StepResult::cron`]), read from the `cron` row through the
    /// driver's own connection rather than `get_option()`, so no filter runs and nothing is cached or written.
    /// Overrides the scenario's `cron`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cron: Option<bool>,
}

/// What one area recorded from one WordPress release.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fixture {
    pub wordpress: String,
    pub results: BTreeMap<String, Vec<StepResult>>,
}

/// What one step did.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StepResult {
    pub returned: Value,
    pub invocations: Vec<Invocation>,
    pub globals: Globals,
    /// The area's own snapshot after the step (`SpeedySpecCompat::$state`), when its support file sets one.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub state: Value,
    /// The rows of the tables the step snapshots, by table, each ordered by its primary key; null when it snapshots
    /// none, and `{"threw": .., "message": ..}` when reading them failed.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub snapshot: Value,
    /// The `cron` option's schedule after the step, normalised: one `{timestamp, hook, schedule, interval, args}` per
    /// event, ordered by timestamp, hook and argument key, without the option's `version`; null when the step does
    /// not report it, and `{"threw": .., "message": ..}` when reading it failed.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub cron: Value,
}

/// One callback fixture's invocation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Invocation {
    pub fixture: String,
    pub args: Value,
    /// What a `record_current_filter` fixture saw.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed: Option<Value>,
}

/// The hook globals after a step, normalised (ordered pairs, labelled callbacks).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Globals {
    pub wp_filter: Value,
    pub wp_actions: Value,
    pub wp_filters: Value,
    pub wp_current_filter: Value,
}

/// The documented breaks of an area.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Breaks {
    pub breaks: Vec<Break>,
}

/// A step allowed to differ from WordPress (every step of the scenario when `step` is absent), or, with `field`,
/// only that top-level field of the step: the rest of the step is still compared.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Break {
    pub scenario: String,
    #[serde(default)]
    pub step: Option<usize>,
    /// The one field allowed to differ: a member of [`StepResult`] (`returned`, `invocations`, `globals`, `state`,
    /// `snapshot`, `cron`), or else a top-level key of what the step returned (an object's key, or a key of the
    /// driver's `{"array": [[key, value], ..]}` pairs). Absent, the whole step may differ.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    pub why: String,
}

impl Breaks {
    fn matching(&self, scenario: &str, step: usize) -> impl Iterator<Item = &Break> {
        self.breaks
            .iter()
            .filter(move |b| b.scenario == scenario && b.step.is_none_or(|s| s == step))
    }

    /// Whether the whole of `scenario`'s step `step` may differ: a matching break names no field.
    pub fn allows_step(&self, scenario: &str, step: usize) -> bool {
        self.matching(scenario, step).any(|b| b.field.is_none())
    }

    /// The fields of `scenario`'s step `step` that may differ (the matching breaks that name one).
    pub fn fields(&self, scenario: &str, step: usize) -> Vec<&str> {
        self.matching(scenario, step)
            .filter_map(|b| b.field.as_deref())
            .collect()
    }
}

/// `step` with each of `fields` taken out, so the rest of it can be compared: a [`StepResult`] member is emptied
/// (null, or no invocations), and any other name is removed from the top level of what the step returned.
pub fn without_fields(step: &StepResult, fields: &[&str]) -> StepResult {
    let mut step = step.clone();
    for field in fields {
        match *field {
            "returned" => step.returned = Value::Null,
            "invocations" => step.invocations.clear(),
            "globals" => {
                step.globals = Globals {
                    wp_filter: Value::Null,
                    wp_actions: Value::Null,
                    wp_filters: Value::Null,
                    wp_current_filter: Value::Null,
                }
            }
            "state" => step.state = Value::Null,
            "snapshot" => step.snapshot = Value::Null,
            "cron" => step.cron = Value::Null,
            key => remove_key(&mut step.returned, key),
        }
    }
    step
}

/// Removes `key` from the top level of a returned value: an object's member, or the driver's `{"array": [[key,
/// value], ..]}` pair of that key.
fn remove_key(returned: &mut Value, key: &str) {
    let Value::Object(map) = returned else {
        return;
    };
    if map.len() == 1
        && let Some(Value::Array(pairs)) = map.get_mut("array")
    {
        pairs.retain(|pair| pair.get(0).and_then(Value::as_str) != Some(key));
        return;
    }
    map.remove(key);
}

/// Runs scenarios on one side (WordPress's code, or a port).
pub trait ScenarioRunner {
    fn run(&mut self, scenario: &Scenario) -> Result<Vec<StepResult>, String>;
}

/// A scenario whose replay differs from the fixture: the first differing step.
#[derive(Clone, Debug, PartialEq)]
pub struct Mismatch {
    pub scenario: String,
    pub step: usize,
    pub expected: Option<StepResult>,
    pub actual: Option<StepResult>,
    pub detail: String,
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, step {}: {}", self.scenario, self.step, self.detail)
    }
}

/// Where the catalogues and fixtures live: `$SPEEDYSPEC_COMPAT_DIR`. There is no fallback: a repository that holds a
/// catalogue sets the variable in its `.cargo/config.toml` (`[env]`, `relative = true`). Without it, an error saying
/// to set `SPEEDYSPEC_COMPAT_DIR`.
pub fn try_compat_dir() -> Result<PathBuf, String> {
    std::env::var_os("SPEEDYSPEC_COMPAT_DIR")
        .map(PathBuf::from)
        .ok_or_else(|| "no compat catalogue: set SPEEDYSPEC_COMPAT_DIR".to_owned())
}

/// [`try_compat_dir`] for the recording and replaying tools, which cannot go on without the catalogue: panics with
/// its error when there is none.
pub fn compat_dir() -> PathBuf {
    try_compat_dir().unwrap_or_else(|e| panic!("{e}"))
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// The fixture file of `version`: `wordpress-<version>.json`, or `wordpress-<version>-multisite.json` for the
/// scenarios marked `multisite`.
pub fn fixture_name(version: &str, multisite: bool) -> String {
    if multisite {
        format!("wordpress-{version}-multisite.json")
    } else {
        format!("wordpress-{version}.json")
    }
}

/// The catalogue, the fixture of the pinned WordPress release, and the breaks of `area`: its single-site scenarios.
pub fn load(area: &str) -> Result<(Catalogue, Fixture, Breaks), String> {
    load_for(area, false)
}

/// The catalogue's scenarios recorded single site (`multisite` false) or on multisite (true), their fixture, and the
/// breaks of `area`.
pub fn load_for(area: &str, multisite: bool) -> Result<(Catalogue, Fixture, Breaks), String> {
    let dir = compat_dir().join(area);
    let mut catalogue: Catalogue = read_json(&dir.join("scenarios.json"))?;
    catalogue.scenarios.retain(|s| s.multisite == multisite);
    let version = record::try_area_wordpress(area)?;
    let fixture = read_json(&dir.join(fixture_name(&version, multisite)))?;
    let breaks_path = dir.join("breaks.json");
    let breaks = if breaks_path.exists() {
        read_json(&breaks_path)?
    } else {
        Breaks::default()
    };
    Ok((catalogue, fixture, breaks))
}

/// Replays `area`'s single-site catalogue through `runner` against its fixture.
pub fn replay(area: &str, runner: &mut dyn ScenarioRunner) -> Vec<Mismatch> {
    replay_for(area, false, runner)
}

/// Replays `area`'s single-site or multisite scenarios through `runner` against their fixture.
pub fn replay_for(area: &str, multisite: bool, runner: &mut dyn ScenarioRunner) -> Vec<Mismatch> {
    match load_for(area, multisite) {
        Ok((catalogue, fixture, breaks)) => replay_with(&catalogue, &fixture, &breaks, runner),
        Err(why) => vec![Mismatch {
            scenario: format!("<{area}>"),
            step: 0,
            expected: None,
            actual: None,
            detail: format!("the compatibility files cannot be loaded: {why}"),
        }],
    }
}

/// Replays `catalogue` through `runner`, comparing each step to `fixture` exactly; at most one mismatch per scenario.
///
/// A break is a mismatch too when the scenario otherwise matches and the break was never needed: it is declared on a
/// step (or field) that already matches WordPress, on a step the scenario doesn't have, or, naming no step, on a
/// scenario none of whose steps differ. A stale break would hide a later regression, so it is reported to be removed.
pub fn replay_with(
    catalogue: &Catalogue,
    fixture: &Fixture,
    breaks: &Breaks,
    runner: &mut dyn ScenarioRunner,
) -> Vec<Mismatch> {
    let mut mismatches = Vec::new();
    for scenario in &catalogue.scenarios {
        let mismatch = |step: usize,
                        expected: Option<&StepResult>,
                        actual: Option<&StepResult>,
                        detail: String| {
            Mismatch {
                scenario: scenario.name.clone(),
                step,
                expected: expected.cloned(),
                actual: actual.cloned(),
                detail,
            }
        };
        let Some(expected) = fixture.results.get(&scenario.name) else {
            mismatches.push(mismatch(
                0,
                None,
                None,
                "the fixture has no result for this scenario".into(),
            ));
            continue;
        };
        let actual = match runner.run(scenario) {
            Ok(actual) => actual,
            Err(why) => {
                mismatches.push(mismatch(
                    0,
                    expected.first(),
                    None,
                    format!("the runner failed: {why}"),
                ));
                continue;
            }
        };
        let declared: Vec<&Break> = breaks
            .breaks
            .iter()
            .filter(|b| b.scenario == scenario.name)
            .collect();
        let mut needed = vec![false; declared.len()];
        let mut failed = false;
        for step in 0..expected.len().max(actual.len()) {
            let (full_want, full_got) = (expected.get(step), actual.get(step));
            for (index, declared) in declared.iter().enumerate() {
                if declared.step.is_none_or(|s| s == step)
                    && break_needed(declared, breaks, &scenario.name, step, full_want, full_got)
                {
                    needed[index] = true;
                }
            }
            if breaks.allows_step(&scenario.name, step) {
                continue;
            }
            let fields = breaks.fields(&scenario.name, step);
            let (want, got) = (
                expected.get(step).map(|s| without_fields(s, &fields)),
                actual.get(step).map(|s| without_fields(s, &fields)),
            );
            let (want, got) = (want.as_ref(), got.as_ref());
            if want == got {
                continue;
            }
            let detail = match (want, got) {
                (Some(want), Some(got)) => describe(want, got),
                (Some(_), None) => "the port stopped before this step".into(),
                (None, _) => "the port ran a step WordPress did not".into(),
            };
            mismatches.push(mismatch(step, want, got, detail));
            failed = true;
            break;
        }
        if failed {
            continue;
        }
        if let Some(unused) = declared
            .iter()
            .zip(&needed)
            .find_map(|(b, needed)| (!needed).then_some(*b))
        {
            let what = match &unused.field {
                Some(field) => format!("field `{field}`"),
                None => "the whole step".to_owned(),
            };
            let step = unused.step.unwrap_or(0);
            mismatches.push(mismatch(
                step,
                expected.get(step),
                actual.get(step),
                format!(
                    "breaks.json declares a break ({what}{}) where the port already matches WordPress: remove it",
                    match unused.step {
                        Some(_) => "",
                        None => ", every step",
                    }
                ),
            ));
        }
    }
    mismatches
}

/// Whether `declared`, a break on `scenario`'s step `step`, is needed there: without it, the step would differ.
/// A break naming no field is needed when the steps differ at all; a break naming a field, when they differ once the
/// step's other tolerated fields are taken out but that one is kept.
fn break_needed(
    declared: &Break,
    breaks: &Breaks,
    scenario: &str,
    step: usize,
    want: Option<&StepResult>,
    got: Option<&StepResult>,
) -> bool {
    let Some(field) = declared.field.as_deref() else {
        return want != got;
    };
    let others: Vec<&str> = breaks
        .fields(scenario, step)
        .into_iter()
        .filter(|other| *other != field)
        .collect();
    want.map(|s| without_fields(s, &others)) != got.map(|s| without_fields(s, &others))
}

fn describe(want: &StepResult, got: &StepResult) -> String {
    let pair = |w: &Value, g: &Value| format!("expected {}, got {}", to_text(w), to_text(g));
    if want.returned != got.returned {
        return format!("returned: {}", pair(&want.returned, &got.returned));
    }
    if want.invocations != got.invocations {
        let as_value = |i: &[Invocation]| serde_json::to_value(i).unwrap_or(Value::Null);
        return format!(
            "invocations: {}",
            pair(&as_value(&want.invocations), &as_value(&got.invocations))
        );
    }
    let (w, g) = (&want.globals, &got.globals);
    for (name, a, b) in [
        ("$wp_filter", &w.wp_filter, &g.wp_filter),
        ("$wp_actions", &w.wp_actions, &g.wp_actions),
        ("$wp_filters", &w.wp_filters, &g.wp_filters),
        (
            "$wp_current_filter",
            &w.wp_current_filter,
            &g.wp_current_filter,
        ),
    ] {
        if a != b {
            return format!("{name}: {}", pair(a, b));
        }
    }
    for (name, a, b) in [
        ("state", &want.state, &got.state),
        ("snapshot", &want.snapshot, &got.snapshot),
        ("cron", &want.cron, &got.cron),
    ] {
        if a != b {
            return format!("{name}: {}", pair(a, b));
        }
    }
    "the results differ".into()
}

fn to_text(value: &Value) -> String {
    let text = serde_json::to_string(value).unwrap_or_default();
    if text.len() > 600 {
        format!("{}…", &text[..text.floor_char_boundary(600)])
    } else {
        text
    }
}

/// Serialises the crate's tests that read or change `SPEEDYSPEC_COMPAT_DIR`: the process environment is shared
/// between test threads.
#[cfg(test)]
pub(crate) static COMPAT_DIR_VARIABLE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::{COMPAT_DIR_VARIABLE, try_compat_dir};

    #[test]
    fn without_the_variable_there_is_no_catalogue() {
        let _held = COMPAT_DIR_VARIABLE
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let saved = std::env::var_os("SPEEDYSPEC_COMPAT_DIR");
        // SAFETY: every test in this crate that reads the variable holds `COMPAT_DIR_VARIABLE`, so no other thread
        // reads it while it is changed.
        unsafe { std::env::remove_var("SPEEDYSPEC_COMPAT_DIR") };
        let result = try_compat_dir();
        if let Some(dir) = saved {
            // SAFETY: as above.
            unsafe { std::env::set_var("SPEEDYSPEC_COMPAT_DIR", dir) };
        }
        assert_eq!(
            result,
            Err("no compat catalogue: set SPEEDYSPEC_COMPAT_DIR".to_owned())
        );
    }
}
