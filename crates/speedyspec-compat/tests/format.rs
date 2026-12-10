//! The scenario and fixture formats, and the replayer's comparison.

use serde_json::json;
use speedyspec_compat::{
    Breaks, Catalogue, Fixture, Globals, Invocation, Mismatch, Scenario, ScenarioRunner,
    StepResult, replay_with, without_fields,
};

fn result(returned: serde_json::Value) -> StepResult {
    StepResult {
        returned,
        invocations: vec![Invocation {
            fixture: "a".into(),
            args: json!(["x"]),
            observed: None,
        }],
        globals: Globals {
            wp_filter: json!([]),
            wp_actions: json!([]),
            wp_filters: json!([]),
            wp_current_filter: json!([]),
        },
        state: serde_json::Value::Null,
        snapshot: serde_json::Value::Null,
        cron: serde_json::Value::Null,
    }
}

fn catalogue() -> Catalogue {
    serde_json::from_value(json!({
        "area": "hooks",
        "scenarios": [
            { "name": "one", "steps": [
                { "call": "add_filter", "args": ["f", { "callback": "append", "with": { "suffix": "-a" }, "kind": "closure", "label": "a" }] },
                { "call": "apply_filters", "args": ["f", "x"] },
                { "call": "has_filter", "args": ["f"] }
            ] },
            { "name": "two", "steps": [ { "call": "did_filter", "args": ["f"] } ] }
        ]
    }))
    .expect("the catalogue parses")
}

fn fixture() -> Fixture {
    let mut results = std::collections::BTreeMap::new();
    results.insert(
        "one".to_string(),
        vec![
            result(json!(true)),
            result(json!("x-a")),
            result(json!(true)),
        ],
    );
    results.insert("two".to_string(), vec![result(json!(0))]);
    Fixture {
        wordpress: "7.1.5".into(),
        results,
    }
}

/// Answers with the fixture, except where told otherwise.
struct Fake(Vec<(&'static str, usize, serde_json::Value)>);

impl ScenarioRunner for Fake {
    fn run(&mut self, scenario: &Scenario) -> Result<Vec<StepResult>, String> {
        let mut results = fixture().results.remove(&scenario.name).unwrap();
        for (name, step, value) in &self.0 {
            if *name == scenario.name {
                results[*step].returned = value.clone();
            }
        }
        Ok(results)
    }
}

#[test]
fn scenario_format_round_trips() {
    let catalogue = catalogue();
    let text = serde_json::to_string(&catalogue).unwrap();
    let again: Catalogue = serde_json::from_str(&text).unwrap();
    assert_eq!(again, catalogue);
    let callback = &catalogue.scenarios[0].steps[0].args[1];
    assert_eq!(callback["callback"], "append");
    let fixture = fixture();
    let again: Fixture = serde_json::from_str(&serde_json::to_string(&fixture).unwrap()).unwrap();
    assert_eq!(again, fixture);
}

#[test]
fn the_hook_catalogue_parses_and_names_are_unique() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../compat/hooks/scenarios.json"
    ))
    .unwrap();
    let catalogue: Catalogue = serde_json::from_str(&text).unwrap();
    assert_eq!(catalogue.area, "hooks");
    let mut names: Vec<&str> = catalogue
        .scenarios
        .iter()
        .map(|s| s.name.as_str())
        .collect();
    names.sort();
    let count = names.len();
    names.dedup();
    assert_eq!(names.len(), count, "scenario names are unique");
}

#[test]
fn replay_reports_first_mismatch_with_scenario_and_step() {
    let mut runner = Fake(vec![("one", 1, json!("x-b")), ("one", 2, json!(false))]);
    let mismatches = replay_with(&catalogue(), &fixture(), &Breaks::default(), &mut runner);
    assert_eq!(mismatches.len(), 1, "{mismatches:?}");
    let Mismatch { scenario, step, .. } = &mismatches[0];
    assert_eq!((scenario.as_str(), *step), ("one", 1));
    let text = mismatches[0].to_string();
    assert!(
        text.contains("one") && text.contains("step 1") && text.contains("x-b"),
        "{text}"
    );
    let mut clean = Fake(vec![]);
    assert!(replay_with(&catalogue(), &fixture(), &Breaks::default(), &mut clean).is_empty());
}

#[test]
fn listed_break_is_tolerated_and_unlisted_is_not() {
    let breaks: Breaks = serde_json::from_value(json!({
        "breaks": [ { "scenario": "one", "step": 1, "why": "replacing a hook global wholesale" } ]
    }))
    .unwrap();
    let mut listed = Fake(vec![("one", 1, json!("other"))]);
    assert!(replay_with(&catalogue(), &fixture(), &breaks, &mut listed).is_empty());
    let mut unlisted = Fake(vec![("one", 1, json!("other")), ("two", 0, json!(9))]);
    let mismatches = replay_with(&catalogue(), &fixture(), &breaks, &mut unlisted);
    assert_eq!(mismatches.len(), 1, "{mismatches:?}");
    assert_eq!(
        (mismatches[0].scenario.as_str(), mismatches[0].step),
        ("two", 0)
    );
}

/// A report as the driver returns it: `{"array": [[key, value], ..]}` pairs.
fn report(options: serde_json::Value, result: serde_json::Value) -> serde_json::Value {
    json!({ "array": [["result", result], ["options", options]] })
}

/// Answers each step of `one` with the given report.
struct Reports(Vec<serde_json::Value>);

impl ScenarioRunner for Reports {
    fn run(&mut self, scenario: &Scenario) -> Result<Vec<StepResult>, String> {
        if scenario.name == "one" {
            return Ok(self.0.iter().cloned().map(result).collect());
        }
        Ok(fixture().results.remove(&scenario.name).unwrap())
    }
}

#[test]
fn a_field_break_tolerates_only_that_field() {
    let mut fixture = fixture();
    let recorded = [
        report(json!("rows"), json!(1)),
        report(json!("rows"), json!(2)),
        report(json!("rows"), json!(3)),
    ];
    fixture
        .results
        .insert("one".into(), recorded.iter().cloned().map(result).collect());
    let breaks: Breaks = serde_json::from_value(json!({
        "breaks": [ { "scenario": "one", "step": 1, "field": "options", "why": "no rows are written" } ]
    }))
    .unwrap();
    assert_eq!(breaks.fields("one", 1), vec!["options"]);
    assert!(!breaks.allows_step("one", 1));
    // The named field differs: tolerated.
    let mut only_options = Reports(vec![
        recorded[0].clone(),
        report(json!("none"), json!(2)),
        recorded[2].clone(),
    ]);
    assert!(replay_with(&catalogue(), &fixture, &breaks, &mut only_options).is_empty());
    // Another field of the same step differs: still a mismatch, and the reported steps leave the named field out.
    let mut result_too = Reports(vec![
        recorded[0].clone(),
        report(json!("none"), json!(9)),
        recorded[2].clone(),
    ]);
    let mismatches = replay_with(&catalogue(), &fixture, &breaks, &mut result_too);
    assert_eq!(mismatches.len(), 1, "{mismatches:?}");
    assert_eq!(
        (mismatches[0].scenario.as_str(), mismatches[0].step),
        ("one", 1)
    );
    let shown = serde_json::to_string(&mismatches[0].actual).unwrap();
    assert!(shown.contains('9') && !shown.contains("none"), "{shown}");
    // The same field differing in a step the break does not name: a mismatch.
    let mut other_step = Reports(vec![
        recorded[0].clone(),
        recorded[1].clone(),
        report(json!("none"), json!(3)),
    ]);
    let mismatches = replay_with(&catalogue(), &fixture, &breaks, &mut other_step);
    assert_eq!(
        (mismatches.len(), mismatches[0].step),
        (1, 2),
        "{mismatches:?}"
    );
}

/// The one mismatch `breaks` give against a clean replay: each break is declared on a step that already matches.
fn stale(breaks: serde_json::Value) -> Vec<Mismatch> {
    let breaks: Breaks = serde_json::from_value(breaks).unwrap();
    replay_with(&catalogue(), &fixture(), &breaks, &mut Fake(vec![]))
}

#[test]
fn a_break_on_a_step_that_already_matches_is_flagged() {
    let mismatches = stale(json!({
        "breaks": [ { "scenario": "one", "step": 1, "why": "no longer differs" } ]
    }));
    assert_eq!(mismatches.len(), 1, "{mismatches:?}");
    assert_eq!(
        (mismatches[0].scenario.as_str(), mismatches[0].step),
        ("one", 1)
    );
    let text = mismatches[0].to_string();
    assert!(
        text.contains("breaks.json") && text.contains("already matches"),
        "{text}"
    );
    // The same break, needed: no mismatch.
    let breaks: Breaks = serde_json::from_value(json!({
        "breaks": [ { "scenario": "one", "step": 1, "why": "differs" } ]
    }))
    .unwrap();
    let mut differs = Fake(vec![("one", 1, json!("other"))]);
    assert!(replay_with(&catalogue(), &fixture(), &breaks, &mut differs).is_empty());
}

#[test]
fn a_field_break_on_a_field_that_already_matches_is_flagged() {
    let mut fixture = fixture();
    let recorded = [
        report(json!("rows"), json!(1)),
        report(json!("rows"), json!(2)),
        report(json!("rows"), json!(3)),
    ];
    fixture
        .results
        .insert("one".into(), recorded.iter().cloned().map(result).collect());
    let breaks: Breaks = serde_json::from_value(json!({
        "breaks": [
            { "scenario": "one", "step": 1, "field": "options", "why": "no rows are written" },
            { "scenario": "one", "step": 1, "field": "result", "why": "no longer differs" }
        ]
    }))
    .unwrap();
    // `options` differs, `result` doesn't: the `result` break is flagged.
    let mut only_options = Reports(vec![
        recorded[0].clone(),
        report(json!("none"), json!(2)),
        recorded[2].clone(),
    ]);
    let mismatches = replay_with(&catalogue(), &fixture, &breaks, &mut only_options);
    assert_eq!(mismatches.len(), 1, "{mismatches:?}");
    assert_eq!(mismatches[0].step, 1);
    assert!(
        mismatches[0].detail.contains("`result`"),
        "{}",
        mismatches[0]
    );
    // Both differ: both are needed.
    let mut both = Reports(vec![
        recorded[0].clone(),
        report(json!("none"), json!(9)),
        recorded[2].clone(),
    ]);
    assert!(replay_with(&catalogue(), &fixture, &breaks, &mut both).is_empty());
}

#[test]
fn a_scenario_break_no_step_needs_is_flagged() {
    let mismatches = stale(json!({
        "breaks": [ { "scenario": "two", "why": "no longer differs" } ]
    }));
    assert_eq!(mismatches.len(), 1, "{mismatches:?}");
    assert_eq!(
        (mismatches[0].scenario.as_str(), mismatches[0].step),
        ("two", 0)
    );
    // A break on a step the scenario doesn't have is flagged too.
    let mismatches = stale(json!({
        "breaks": [ { "scenario": "two", "step": 4, "why": "the step was removed" } ]
    }));
    assert_eq!(
        (mismatches.len(), mismatches[0].step),
        (1, 4),
        "{mismatches:?}"
    );
}

#[test]
fn a_real_mismatch_is_reported_before_a_stale_break() {
    let breaks: Breaks = serde_json::from_value(json!({
        "breaks": [ { "scenario": "one", "step": 0, "why": "no longer differs" } ]
    }))
    .unwrap();
    let mut runner = Fake(vec![("one", 2, json!(false))]);
    let mismatches = replay_with(&catalogue(), &fixture(), &breaks, &mut runner);
    assert_eq!(
        (mismatches.len(), mismatches[0].step),
        (1, 2),
        "{mismatches:?}"
    );
    assert!(
        mismatches[0].detail.contains("returned"),
        "{}",
        mismatches[0]
    );
}

#[test]
fn without_fields_empties_members_and_removes_returned_keys() {
    let step = result(json!({ "options": 1, "log": 2 }));
    let stripped = without_fields(&step, &["options", "invocations"]);
    assert_eq!(stripped.returned, json!({ "log": 2 }));
    assert!(stripped.invocations.is_empty());
    let pairs = result(report(json!("rows"), json!(1)));
    assert_eq!(
        without_fields(&pairs, &["options"]).returned,
        json!({ "array": [["result", 1]] })
    );
}

#[test]
fn state_round_trips() {
    let mut with = result(json!(1));
    with.state = json!({ "last_query": "SELECT 1" });
    let text = serde_json::to_string(&with).unwrap();
    assert_eq!(serde_json::from_str::<StepResult>(&text).unwrap(), with);
    let without = serde_json::to_string(&result(json!(1))).unwrap();
    assert!(!without.contains("state"), "{without}");
    let old: StepResult = serde_json::from_str(&without).unwrap();
    assert_eq!(old.state, serde_json::Value::Null);
}

#[test]
fn the_compat_dir_is_the_environment_s_and_nothing_else() {
    // One test, so nothing else reads the variable while it changes.
    let dir = tempfile::tempdir().unwrap();
    // SAFETY: no other test in this binary reads or writes the environment.
    unsafe { std::env::set_var("SPEEDYSPEC_COMPAT_DIR", dir.path()) };
    assert_eq!(speedyspec_compat::try_compat_dir().unwrap(), dir.path());
    assert_eq!(speedyspec_compat::compat_dir(), dir.path());
    // SAFETY: as above.
    unsafe { std::env::remove_var("SPEEDYSPEC_COMPAT_DIR") };
    assert_eq!(
        speedyspec_compat::try_compat_dir(),
        Err("no compat catalogue: set SPEEDYSPEC_COMPAT_DIR".to_owned())
    );
}

#[test]
fn write_options_round_trip_and_stay_out_when_unset() {
    let scenario: Scenario = serde_json::from_value(json!({
        "name": "writes", "clock": 1767225600, "user": 1, "snapshot": ["wp_posts"], "cron": true,
        "steps": [
            { "call": "wp_insert_post", "args": [{}], "clock": 1767225660, "user": 2, "snapshot": [], "cron": false },
            { "call": "get_post", "args": [1] }
        ]
    }))
    .unwrap();
    assert_eq!(scenario.clock, Some(1_767_225_600));
    assert_eq!(scenario.steps[0].snapshot, Some(vec![]));
    assert!(scenario.uses_clock());
    let again: Scenario = serde_json::from_str(&serde_json::to_string(&scenario).unwrap()).unwrap();
    assert_eq!(again, scenario);
    let plain = &catalogue().scenarios[0];
    assert!(!plain.uses_clock());
    let text = serde_json::to_string(plain).unwrap();
    for field in ["clock", "user", "snapshot", "cron"] {
        assert!(!text.contains(field), "{text}");
    }
}

#[test]
fn snapshot_and_cron_round_trip_and_a_difference_is_a_mismatch() {
    let mut with = result(json!(1));
    with.snapshot = json!({ "array": [["wp_posts", { "array": [] }]] });
    with.cron = json!({ "array": [] });
    let text = serde_json::to_string(&with).unwrap();
    assert_eq!(serde_json::from_str::<StepResult>(&text).unwrap(), with);
    let without = serde_json::to_string(&result(json!(1))).unwrap();
    assert!(
        !without.contains("snapshot") && !without.contains("cron"),
        "{without}"
    );

    struct Snapshots(serde_json::Value);
    impl ScenarioRunner for Snapshots {
        fn run(&mut self, scenario: &Scenario) -> Result<Vec<StepResult>, String> {
            let mut results = fixture().results.remove(&scenario.name).unwrap();
            if scenario.name == "two" {
                results[0].snapshot = self.0.clone();
            }
            Ok(results)
        }
    }
    let mut runner = Snapshots(json!({ "array": [["wp_posts", { "array": [[0, "row"]] }]] }));
    let mismatches = replay_with(&catalogue(), &fixture(), &Breaks::default(), &mut runner);
    assert_eq!(mismatches.len(), 1, "{mismatches:?}");
    assert!(
        mismatches[0].detail.starts_with("snapshot: "),
        "{}",
        mismatches[0].detail
    );
}
