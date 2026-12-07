//! The offline journal contracts' surface: entries parse and round trip, times keep their milliseconds, results and
//! diffs keep the JSON the detached admin reads, and every port stays object-safe.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use speedyspec_admin_contracts::{AdminCall, AdminError, AdminReply, RouteName};
use speedyspec_admin_journal_contracts::{
    ADMIN_CLOCK, AdminClock, CLAIM_TTL_SECS, Claim, ENTRY_TRANSACTION, EntryId, EntryResult,
    EntryStatus, EntryTransaction, FIELD_SOURCES, FieldDiff, FieldSource, FieldSources,
    JOURNAL_STORE, JournalEntry, JournalError, JournalStore, LineHunk, MAX_ENTRIES, PURGE_LIMIT,
    RETENTION_SECS, ROUTE_RUNNER, ReviewMode, RouteRunner, StoredEntry,
};
use speedyspec_operation_contracts::Value;
use speedyspec_rest_contracts::RestMethod;

const ID: &str = "0b9c7e2a-4d1f-4c8e-9a3b-5f6d7e8a9b0c";

fn s(v: &str) -> Value {
    Value::from(v)
}

fn entry_json(with_base: bool) -> Value {
    let mut entries = vec![
        ("id", s(ID)),
        ("route", s("ss-admin-api/settings-update")),
        (
            "params",
            Value::map([
                ("method", s("POST")),
                ("path", Value::map([("id", Value::Int(7))])),
                ("query", Value::map([("context", s("edit"))])),
                ("body", Value::map([("blogname", s("Offline title"))])),
            ]),
        ),
        ("createdAt", s("2026-12-03T08:00:00.123Z")),
        ("clientNow", s("2026-12-03T08:00:05.000Z")),
        ("review", s("always")),
    ];
    if with_base {
        entries.push((
            "base",
            Value::map([
                ("resource", s("option:blogname")),
                ("fields", Value::map([("blogname", s("Base title"))])),
            ]),
        ));
    }
    Value::map(entries)
}

fn without(v: &Value, key: &str) -> Value {
    let Value::Map(map) = v else { panic!("a map") };
    Value::Map(
        map.iter()
            .filter(|(k, _)| k.as_str() != key)
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    )
}

fn with(v: &Value, key: &str, value: Value) -> Value {
    let Value::Map(map) = v else { panic!("a map") };
    let mut map = map.clone();
    map.insert(key.to_owned(), value);
    Value::Map(map)
}

fn invalid(v: &Value) -> String {
    match JournalEntry::from_value(v) {
        Err(JournalError::Invalid(field)) => field,
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn entry_round_trips() {
    for with_base in [true, false] {
        let json = entry_json(with_base);
        let entry = JournalEntry::from_value(&json).unwrap();
        assert_eq!(entry.id.as_str(), ID);
        assert_eq!(entry.route.as_str(), "ss-admin-api/settings-update");
        assert_eq!(entry.params.method, Some(RestMethod::Post));
        assert_eq!(entry.params.path.get("id"), Some(&Value::Int(7)));
        assert_eq!(entry.base.is_some(), with_base);
        assert_eq!(entry.to_value(), json);
        assert_eq!(JournalEntry::from_value(&entry.to_value()).unwrap(), entry);
    }
}

#[test]
fn review_defaults_to_conflicts() {
    let entry = JournalEntry::from_value(&without(&entry_json(false), "review")).unwrap();
    assert_eq!(entry.review, ReviewMode::Conflicts);
    assert_eq!(
        invalid(&with(&entry_json(false), "review", s("never"))),
        "review"
    );
}

#[test]
fn params_default_to_empty() {
    let entry = JournalEntry::from_value(&without(&entry_json(false), "params")).unwrap();
    assert_eq!(entry.params.method, None);
    assert!(entry.params.path.is_empty() && entry.params.query.is_empty());
    assert_eq!(entry.params.body, Value::Map(Default::default()));
}

#[test]
fn rejects_bad_id() {
    assert_eq!(invalid(&with(&entry_json(false), "id", s("x"))), "id");
    assert_eq!(
        invalid(&with(&entry_json(false), "id", Value::Int(1))),
        "id"
    );
    assert_eq!(invalid(&without(&entry_json(false), "id")), "id");
    assert!(EntryId::parse("0b9c7e2a4d1f4c8e9a3b5f6d7e8a9b0c").is_err());
    assert!(EntryId::parse("0b9c7e2a-4d1f-4c8e-9a3b-5f6d7e8a9b0g").is_err());
    let upper = EntryId::parse(&ID.to_uppercase()).unwrap();
    assert_eq!(upper.as_str(), ID);
}

#[test]
fn rejects_other_malformed_fields() {
    assert_eq!(
        invalid(&with(&entry_json(false), "route", s("wp/v2/posts"))),
        "route"
    );
    let params = |p: Value| with(&entry_json(false), "params", p);
    assert_eq!(
        invalid(&params(Value::map([("body", s("x"))]))),
        "params.body"
    );
    assert_eq!(
        invalid(&params(Value::map([("method", s("FETCH"))]))),
        "params.method"
    );
    let bad_base = Value::map([("resource", s("option:x")), ("fields", s("x"))]);
    assert_eq!(
        invalid(&with(&entry_json(false), "base", bad_base)),
        "base.fields"
    );
    assert_eq!(invalid(&Value::List(vec![])), "entry");
}

#[test]
fn rejects_naive_time() {
    let naive = with(&entry_json(false), "createdAt", s("2026-12-03T10:00:00"));
    assert_eq!(invalid(&naive), "createdAt");
    assert_eq!(
        invalid(&without(&entry_json(false), "clientNow")),
        "clientNow"
    );
    assert_eq!(
        invalid(&with(
            &entry_json(false),
            "clientNow",
            s("2026-13-03T10:00:00Z")
        )),
        "clientNow"
    );
    assert_eq!(
        invalid(&with(
            &entry_json(false),
            "clientNow",
            s("2026-02-30T10:00:00Z")
        )),
        "clientNow"
    );
}

#[test]
fn created_at_keeps_millis() {
    let json = with(
        &entry_json(false),
        "createdAt",
        s("2026-12-03T10:00:00.123+02:00"),
    );
    let entry = JournalEntry::from_value(&json).unwrap();
    // 2026-12-03T08:00:00.123Z
    assert_eq!(entry.created_at_ms, 1_796_284_800_123);
    assert_eq!(entry.client_now_ms, 1_796_284_805_000);
    let minus = with(
        &entry_json(false),
        "createdAt",
        s("2026-12-03T03:00:00-05:00"),
    );
    assert_eq!(
        JournalEntry::from_value(&minus).unwrap().created_at_ms,
        1_796_284_800_000
    );
    let epoch = with(&entry_json(false), "createdAt", s("1970-01-01T00:00:00.5Z"));
    assert_eq!(JournalEntry::from_value(&epoch).unwrap().created_at_ms, 500);
    let before = with(
        &entry_json(false),
        "createdAt",
        s("1969-12-31T23:59:59.999Z"),
    );
    assert_eq!(JournalEntry::from_value(&before).unwrap().created_at_ms, -1);
    assert_eq!(
        entry.to_value().get("createdAt"),
        Some(&s("2026-12-03T08:00:00.123Z"))
    );
}

#[test]
fn status_words() {
    let all = [
        (EntryStatus::Applying, "applying", false),
        (EntryStatus::Applied, "applied", false),
        (EntryStatus::Merged, "merged", false),
        (EntryStatus::Duplicate, "duplicate", false),
        (EntryStatus::NeedsReview, "needs-review", true),
        (EntryStatus::Refused, "refused", true),
        (EntryStatus::Failed, "failed", false),
        (EntryStatus::Discarded, "discarded", false),
    ];
    for (status, word, held) in all {
        assert_eq!(status.as_str(), word);
        assert_eq!(EntryStatus::parse(word), Some(status));
        assert_eq!(status.is_held(), held);
    }
    assert_eq!(EntryStatus::parse("pending"), None);
}

fn id() -> EntryId {
    EntryId::parse(ID).unwrap()
}

#[test]
fn result_json_shape() {
    let result = EntryResult {
        id: id(),
        status: EntryStatus::Applied,
        as_of_ms: 1_796_284_800_123,
        result: Some(AdminReply::ok(Value::map([("saved", Value::Bool(true))]))),
        diff: None,
        error: None,
    };
    let expected = Value::map([
        ("id", s(ID)),
        ("status", s("applied")),
        ("asOf", s("2026-12-03T08:00:00.123Z")),
        (
            "result",
            Value::map([
                ("status", Value::Int(200)),
                ("body", Value::map([("saved", Value::Bool(true))])),
            ]),
        ),
    ]);
    assert_eq!(result.to_value(), expected);
    assert_eq!(result.to_value().get("diff"), None);
    assert_eq!(result.to_value().get("error"), None);
}

#[test]
fn result_never_serializes_applying() {
    let error = Value::map([("code", s("ss_admin_journal_in_progress"))]);
    for status in [EntryStatus::Duplicate, EntryStatus::Applying] {
        let result = EntryResult {
            id: id(),
            status,
            as_of_ms: 0,
            result: None,
            diff: None,
            error: Some(error.clone()),
        };
        let json = result.to_value();
        assert_eq!(json.get("status"), Some(&s("duplicate")));
        assert_eq!(json.get("error"), Some(&error));
        assert_eq!(json.get("asOf"), Some(&s("1970-01-01T00:00:00.000Z")));
    }
}

fn diff() -> FieldDiff {
    FieldDiff {
        name: "post_content".into(),
        base: s("a\nb\n"),
        current: s("a\nB\n"),
        offline: s("a\nb2\n"),
        merged: None,
        conflict: true,
        hunks: Some(vec![LineHunk {
            base_start: 1,
            base: vec!["b".into()],
            current: vec!["B".into()],
            offline: vec!["b2".into()],
            merged: None,
            conflict: true,
        }]),
    }
}

#[test]
fn diff_json_shape() {
    let json = diff().to_value();
    let Value::Map(map) = &json else {
        panic!("a map")
    };
    let keys: Vec<&str> = map.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        ["name", "base", "current", "offline", "conflict", "hunks"]
    );
    let Some(Value::List(hunks)) = json.get("hunks") else {
        panic!("hunks")
    };
    let Value::Map(hunk) = &hunks[0] else {
        panic!("a hunk")
    };
    let keys: Vec<&str> = hunk.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        ["baseStart", "base", "current", "offline", "conflict"]
    );
    assert_eq!(hunks[0].get("baseStart"), Some(&Value::Int(1)));
    assert_eq!(hunks[0].get("offline"), Some(&Value::List(vec![s("b2")])));
}

#[test]
fn diff_round_trips_with_merged() {
    let mut full = diff();
    full.merged = Some(s("a\nB2\n"));
    full.conflict = false;
    if let Some(hunks) = full.hunks.as_mut() {
        hunks[0].merged = Some(vec!["B2".into()]);
        hunks[0].conflict = false;
    }
    let json = full.to_value();
    assert_eq!(json.get("merged"), Some(&s("a\nB2\n")));
    assert_eq!(FieldDiff::from_value(&json).unwrap(), full);
    let plain = FieldDiff {
        hunks: None,
        ..diff()
    };
    assert_eq!(plain.to_value().get("hunks"), None);
    assert_eq!(FieldDiff::from_value(&plain.to_value()).unwrap(), plain);
    assert!(FieldDiff::from_value(&s("x")).is_err());
}

#[test]
fn keys_and_limits() {
    assert_eq!(JOURNAL_STORE, "SpeedySpec\\Admin\\JournalStore");
    assert_eq!(ENTRY_TRANSACTION, "SpeedySpec\\Admin\\EntryTransaction");
    assert_eq!(ADMIN_CLOCK, "SpeedySpec\\Admin\\AdminClock");
    assert_eq!(FIELD_SOURCES, "SpeedySpec\\Admin\\FieldSources");
    assert_eq!(ROUTE_RUNNER, "SpeedySpec\\Admin\\RouteRunner");
    assert_eq!(
        (MAX_ENTRIES, RETENTION_SECS, CLAIM_TTL_SECS, PURGE_LIMIT),
        (50, 2_592_000, 300, 500)
    );
}

// --- object safety, through trivial fakes ---

struct Store(RefCell<Vec<StoredEntry>>);

impl JournalStore for Store {
    fn claim(&self, _: &JournalEntry, _: u64, _: i64, _: i64) -> Result<Claim, JournalError> {
        Ok(Claim::Claimed)
    }
    fn record(
        &self,
        _: &EntryId,
        _: EntryStatus,
        _: &EntryResult,
        _: i64,
    ) -> Result<(), JournalError> {
        Ok(())
    }
    fn find(&self, id: &EntryId) -> Result<Option<StoredEntry>, JournalError> {
        Ok(self.0.borrow().iter().find(|e| &e.entry.id == id).cloned())
    }
    fn reclaim(
        &self,
        id: &EntryId,
        user: u64,
        from: &[EntryStatus],
        _: i64,
    ) -> Result<bool, JournalError> {
        Ok(self
            .0
            .borrow()
            .iter()
            .any(|e| &e.entry.id == id && e.user == user && from.contains(&e.status)))
    }
    fn held(
        &self,
        _: u64,
        _: &[EntryStatus],
        _: u32,
        _: u32,
    ) -> Result<(Vec<StoredEntry>, u64), JournalError> {
        Ok((self.0.borrow().clone(), 1))
    }
    fn purge(&self, _: i64, _: u32) -> Result<u64, JournalError> {
        Ok(0)
    }
}

struct NoTransaction;

impl EntryTransaction for NoTransaction {
    fn begin(&self) -> Result<(), JournalError> {
        Ok(())
    }
    fn commit(&self) -> Result<(), JournalError> {
        Err(JournalError::Store("down".into()))
    }
    fn rollback(&self) {}
}

struct FixedClock;

impl AdminClock for FixedClock {
    fn now_ms(&self) -> i64 {
        1_500
    }
    fn as_of_ms(&self) -> Option<i64> {
        None
    }
}

struct Source;

impl FieldSource for Source {
    fn resource(&self, _: &AdminCall) -> String {
        "option:blogname".into()
    }
    fn current(&self, _: &AdminCall, _: &[String]) -> Result<BTreeMap<String, Value>, AdminError> {
        Ok(BTreeMap::new())
    }
}

#[derive(Default)]
struct Sources(RefCell<BTreeMap<RouteName, Rc<dyn FieldSource>>>);

impl FieldSources for Sources {
    fn register(&self, route: RouteName, source: Rc<dyn FieldSource>) {
        self.0.borrow_mut().insert(route, source);
    }
    fn source(&self, route: &RouteName) -> Option<Rc<dyn FieldSource>> {
        self.0.borrow().get(route).cloned()
    }
}

struct Runner;

impl RouteRunner for Runner {
    fn run(&self, _: &AdminCall) -> Result<AdminReply, AdminError> {
        Err(AdminError::Unavailable {
            area: "route".into(),
        })
    }
}

fn call() -> AdminCall {
    AdminCall {
        route: RouteName::new("ss-admin-api/settings-update").unwrap(),
        method: RestMethod::Post,
        path_params: BTreeMap::new(),
        query: BTreeMap::new(),
        body: Value::Null,
        user: Some(1),
        headers: BTreeMap::new(),
        raw_body: Vec::new(),
    }
}

#[test]
fn ports_are_object_safe() {
    let entry = JournalEntry::from_value(&entry_json(true)).unwrap();
    let stored = StoredEntry {
        entry: entry.clone(),
        user: 1,
        as_of_ms: 10,
        status: EntryStatus::NeedsReview,
        result: None,
        received_ms: 11,
        updated_ms: 12,
    };
    let store: Rc<dyn JournalStore> = Rc::new(Store(RefCell::new(vec![stored.clone()])));
    assert!(matches!(store.claim(&entry, 1, 10, 11), Ok(Claim::Claimed)));
    assert_eq!(store.find(&entry.id).unwrap(), Some(stored));
    assert_eq!(
        store.held(1, &[EntryStatus::NeedsReview], 1, 20).unwrap().1,
        1
    );
    assert_eq!(store.purge(0, PURGE_LIMIT).unwrap(), 0);

    let tx: Rc<dyn EntryTransaction> = Rc::new(NoTransaction);
    tx.begin().unwrap();
    assert_eq!(tx.commit(), Err(JournalError::Store("down".into())));
    tx.rollback();

    let clock: Rc<dyn AdminClock> = Rc::new(FixedClock);
    assert_eq!(
        (clock.now_ms(), clock.now(), clock.as_of_ms()),
        (1_500, 1, None)
    );

    let source: Rc<dyn FieldSource> = Rc::new(Source);
    assert_eq!(source.resource(&call()), "option:blogname");
    assert!(source.current(&call(), &[]).unwrap().is_empty());
    assert!(!source.long_text("post_content"));

    let sources: Rc<dyn FieldSources> = Rc::new(Sources::default());
    let route = RouteName::new("ss-admin-api/settings-update").unwrap();
    assert!(sources.source(&route).is_none());
    sources.register(route.clone(), source);
    assert!(sources.source(&route).is_some());

    let runner: Rc<dyn RouteRunner> = Rc::new(Runner);
    assert_eq!(
        runner.run(&call()),
        Err(AdminError::Unavailable {
            area: "route".into()
        })
    );
}

// --- stored results read back; time edge cases ---

#[test]
fn result_round_trips() {
    let full = EntryResult {
        id: id(),
        status: EntryStatus::NeedsReview,
        as_of_ms: 1_796_284_800_123,
        result: Some(AdminReply::ok(Value::map([("saved", Value::Bool(true))]))),
        diff: Some(vec![diff()]),
        error: Some(Value::map([("code", s("ss_admin_journal_conflict"))])),
    };
    assert_eq!(EntryResult::from_value(&full.to_value()).unwrap(), full);
    let bare = EntryResult {
        result: None,
        diff: None,
        error: None,
        status: EntryStatus::Failed,
        ..full.clone()
    };
    assert_eq!(EntryResult::from_value(&bare.to_value()).unwrap(), bare);
    let applying = EntryResult {
        status: EntryStatus::Applying,
        ..bare
    };
    let read = EntryResult::from_value(&applying.to_value()).unwrap();
    assert_eq!(read.status, EntryStatus::Duplicate);
    assert!(EntryResult::from_value(&s("x")).is_err());
    assert!(EntryResult::from_value(&without(&full.to_value(), "asOf")).is_err());
    assert!(EntryResult::from_value(&with(&full.to_value(), "status", s("nope"))).is_err());
}

#[test]
fn field_diff_merged_null_round_trips() {
    let merged_null = FieldDiff {
        merged: Some(Value::Null),
        conflict: false,
        hunks: None,
        ..diff()
    };
    let json = merged_null.to_value();
    assert_eq!(json.get("merged"), Some(&Value::Null));
    assert_eq!(
        FieldDiff::from_value(&json).unwrap().merged,
        Some(Value::Null)
    );
    let absent = FieldDiff {
        merged: None,
        ..merged_null
    };
    assert_eq!(absent.to_value().get("merged"), None);
    assert_eq!(
        FieldDiff::from_value(&absent.to_value()).unwrap().merged,
        None
    );
}

fn created(text: &str) -> Option<i64> {
    JournalEntry::from_value(&with(&entry_json(false), "createdAt", s(text)))
        .ok()
        .map(|e| e.created_at_ms)
}

#[test]
fn time_leap_days() {
    assert!(created("2024-02-29T00:00:00Z").is_some());
    assert!(created("2000-02-29T00:00:00Z").is_some());
    assert!(created("2100-02-29T00:00:00Z").is_none());
    assert!(created("2023-02-29T00:00:00Z").is_none());
}

#[test]
fn time_fraction_truncates_past_millis() {
    assert_eq!(created("1970-01-01T00:00:00.123987Z"), Some(123));
    assert_eq!(created("1970-01-01T00:00:00.9999999999Z"), Some(999));
    assert_eq!(created("1970-01-01T00:00:00.Z"), None);
}

#[test]
fn time_offset_crosses_midnight() {
    assert_eq!(
        created("2026-12-03T01:00:00+02:00"),
        created("2026-12-02T23:00:00Z")
    );
    assert_eq!(
        created("2026-12-02T23:30:00-01:00"),
        created("2026-12-03T00:30:00Z")
    );
}

#[test]
fn time_rejects_bad_offsets_and_leap_seconds() {
    for bad in [
        "2026-12-03T10:00:00+24:00",
        "2026-12-03T10:00:00+02:60",
        "2026-12-03T10:00:00+0200",
        "2026-12-03T10:00:00+02",
        "2026-12-03T10:00:00",
        "2026-12-03T10:00:60Z",
        "2026-12-03T24:00:00Z",
    ] {
        assert_eq!(created(bad), None, "{bad}");
    }
    assert!(created("2026-12-03T10:00:00+23:59").is_some());
}

#[test]
fn field_diff_requires_its_keys() {
    let full = diff().to_value();
    for key in ["name", "base", "current", "offline", "conflict"] {
        let missing = without(&full, key);
        match FieldDiff::from_value(&missing) {
            Err(JournalError::Invalid(field)) => assert_eq!(field, format!("diff.{key}")),
            other => panic!("{key}: {other:?}"),
        }
    }
    // A present null is a value, not an absence.
    let nulls = with(&with(&full, "base", Value::Null), "current", Value::Null);
    assert!(FieldDiff::from_value(&nulls).is_ok());
    assert!(FieldDiff::from_value(&without(&full, "hunks")).is_ok());
}

#[test]
fn entry_params_default_has_a_map_body() {
    let params = speedyspec_admin_journal_contracts::EntryParams::default();
    assert_eq!(params.method, None);
    assert!(params.path.is_empty() && params.query.is_empty());
    assert_eq!(params.body, Value::Map(Default::default()));
}

#[test]
fn reclaim_is_on_the_store_port() {
    let entry = JournalEntry::from_value(&entry_json(false)).unwrap();
    let store: Rc<dyn JournalStore> = Rc::new(Store(RefCell::new(Vec::new())));
    assert_eq!(
        store.reclaim(&entry.id, 1, &[EntryStatus::Refused], 5),
        Ok(false)
    );
}
