use std::str::FromStr;

use rediv_devtools::{
    ErrorRecord, EventLog, LogFilter, LogLevel, NetworkLog, PerformanceMarks, RequestRecord,
    Snapshot, StateInspector, diff_snapshots,
};

fn snap(pairs: &[(&str, &str)]) -> Snapshot {
    Snapshot::from_pairs(pairs.iter().copied())
}

#[test]
fn diff_reports_added_removed_and_changed() {
    let before = snap(&[("count", "1"), ("label", "hi"), ("old", "x")]);
    let after = snap(&[("count", "2"), ("label", "hi"), ("fresh", "y")]);
    let diff = diff_snapshots(&before, &after);
    assert_eq!(diff.added, [("fresh".to_string(), "y".to_string())]);
    assert_eq!(diff.removed, [("old".to_string(), "x".to_string())]);
    assert_eq!(diff.changed.len(), 1);
    assert_eq!(diff.changed[0].key, "count");
    assert_eq!(diff.changed[0].before, "1");
    assert_eq!(diff.changed[0].after, "2");
    assert_eq!(diff.len(), 3);
    assert!(!diff.is_empty());
    assert_eq!(
        diff.format_lines(),
        ["+ fresh = y", "- old = x", "~ count: 1 -> 2"]
    );
    assert!(before.diff(&before.clone()).is_empty());
    assert_eq!(before.diff(&before.clone()).to_string(), "(no changes)");
}

#[test]
fn state_inspector_history_latest_and_names() {
    let mut inspector = StateInspector::new();
    assert_eq!(
        inspector.record("counter", snap(&[("n", "0")]), 0.0),
        Some(1)
    );
    inspector.record_labeled(
        "counter",
        Some("Increment".to_string()),
        snap(&[("n", "1")]),
        10.0,
    );
    inspector.record("form", snap(&[("valid", "false")]), 12.0);
    assert_eq!(inspector.len(), 3);
    assert_eq!(inspector.names(), ["counter", "form"]);
    assert_eq!(inspector.history_for("counter").len(), 2);
    let latest = inspector.latest("counter").unwrap();
    assert_eq!(latest.snapshot.get("n"), Some("1"));
    assert_eq!(latest.label.as_deref(), Some("Increment"));
    assert!(inspector.latest("nope").is_none());
    // Snapshot in effect at a given time.
    assert_eq!(
        inspector
            .snapshot_at("counter", 5.0)
            .unwrap()
            .snapshot
            .get("n"),
        Some("0")
    );
    assert!(inspector.snapshot_at("counter", -1.0).is_none());
    assert!(
        inspector
            .report_text()
            .contains("#2 [10.0ms] counter (Increment) {n=1}")
    );
}

#[test]
fn state_inspector_diffs() {
    let mut inspector = StateInspector::new();
    inspector.record("counter", snap(&[("n", "0")]), 0.0);
    assert!(inspector.diff_latest("counter").is_none());
    inspector.record("counter", snap(&[("n", "1"), ("open", "true")]), 10.0);
    let diff = inspector.diff_latest("counter").unwrap();
    assert_eq!(diff.changed.len(), 1);
    assert_eq!(diff.added.len(), 1);
    let by_sequence = inspector.diff_between(1, 2).unwrap();
    assert_eq!(by_sequence, diff);
    assert!(inspector.diff_between(1, 99).is_none());
}

#[test]
fn state_time_travel_cursor() {
    let mut inspector = StateInspector::new();
    for n in 0..3 {
        inspector.record("counter", snap(&[("n", &n.to_string())]), n as f64 * 10.0);
    }
    assert!(inspector.is_at_latest());
    assert_eq!(inspector.current().unwrap().sequence, 3);
    assert_eq!(inspector.step_back().unwrap().sequence, 2);
    assert_eq!(inspector.step_back().unwrap().sequence, 1);
    assert!(inspector.step_back().is_none());
    assert_eq!(inspector.current().unwrap().sequence, 1);
    assert_eq!(inspector.step_forward().unwrap().sequence, 2);
    // Diff at cursor: n 0 -> 1.
    let diff = inspector.diff_at_cursor().unwrap();
    assert_eq!(diff.changed[0].before, "0");
    assert_eq!(diff.changed[0].after, "1");
    assert!(inspector.jump_to(0));
    assert!(inspector.diff_at_cursor().is_none());
    assert!(!inspector.jump_to(99));
    assert!(inspector.jump_to_sequence(3));
    assert!(inspector.is_at_latest());
    assert!(inspector.step_forward().is_none());
    inspector.step_back();
    inspector.jump_to_latest();
    assert_eq!(inspector.cursor_index(), Some(2));
    // Recording moves the cursor to the new latest.
    inspector.step_back();
    inspector.record("counter", snap(&[("n", "3")]), 30.0);
    assert!(inspector.is_at_latest());
    assert_eq!(inspector.current().unwrap().sequence, 4);
}

#[test]
fn state_inspector_bounded_history_evicts_oldest() {
    let mut inspector = StateInspector::with_capacity(2);
    inspector.record("a", snap(&[("n", "0")]), 0.0);
    inspector.record("a", snap(&[("n", "1")]), 1.0);
    inspector.step_back(); // cursor on sequence 1
    inspector.record("a", snap(&[("n", "2")]), 2.0);
    assert_eq!(inspector.len(), 2);
    assert_eq!(inspector.dropped(), 1);
    assert_eq!(inspector.latest("a").unwrap().sequence, 3);
    assert!(inspector.is_at_latest());

    let mut zero = StateInspector::with_capacity(0);
    assert_eq!(zero.record("a", snap(&[]), 0.0), None);
    assert!(zero.is_empty());
    assert_eq!(zero.dropped(), 1);
    assert!(zero.current().is_none());
}

#[test]
fn log_levels_parse_and_order() {
    assert_eq!(LogLevel::from_str("warn").unwrap(), LogLevel::Warn);
    assert_eq!(LogLevel::from_str(" WARNING ").unwrap(), LogLevel::Warn);
    assert_eq!(LogLevel::from_str("Error").unwrap(), LogLevel::Error);
    assert!(LogLevel::from_str("verbose").is_err());
    assert!(LogLevel::Debug < LogLevel::Info);
    assert!(LogLevel::Info < LogLevel::Warn);
    assert!(LogLevel::Warn < LogLevel::Error);
    assert_eq!(LogLevel::Warn.to_string(), "WARN");
}

#[test]
fn log_ring_filtering_and_counts() {
    let mut log = EventLog::with_capacity(3);
    log.debug("render", "paint start", 0.0);
    log.info("action", "Increment clicked", 5.0);
    log.warn("render", "Counter rendered twice", 6.0);
    log.error("fetch", "request failed", 7.0);
    // Capacity 3: the debug entry was evicted.
    assert_eq!(log.len(), 3);
    assert_eq!(log.dropped(), 1);
    assert_eq!(log.at_least(LogLevel::Warn).len(), 2);
    assert_eq!(log.by_category("render").len(), 1);
    assert_eq!(log.search("counter").len(), 1);
    assert_eq!(log.search("COUNTER").len(), 1);
    let filter = LogFilter::new()
        .min_level(LogLevel::Info)
        .category("action")
        .contains("increment");
    assert_eq!(log.filter(&filter).len(), 1);
    assert_eq!(
        log.count_by_level(),
        vec![
            (LogLevel::Debug, 0),
            (LogLevel::Info, 1),
            (LogLevel::Warn, 1),
            (LogLevel::Error, 1),
        ]
    );
    assert_eq!(log.categories(), ["action", "render", "fetch"]);
    let first = log.entries().next().unwrap();
    assert_eq!(first.format(), "[5.0ms] INFO [action] Increment clicked");
    assert!(log.report_text().contains("WARN [render]"));
    assert_eq!(
        log.format_filtered(&LogFilter::new().category("nope")),
        "(no log entries)"
    );
}

#[test]
fn log_records_errors_separately_and_mirrors_them() {
    let mut log = EventLog::new();
    log.record_error(
        ErrorRecord::new("index out of bounds", 42.0)
            .with_location("src/app.rs:10:5")
            .with_backtrace("frame 1\nframe 2"),
    );
    assert_eq!(log.errors().count(), 1);
    let error = log.errors().next().unwrap();
    assert_eq!(error.summary(), "index out of bounds (at src/app.rs:10:5)");
    assert_eq!(error.backtrace.as_deref(), Some("frame 1\nframe 2"));
    let entries: Vec<_> = log.entries().collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].level, LogLevel::Error);
    assert_eq!(entries[0].category, "error");
    assert!(entries[0].message.contains("index out of bounds"));
    log.clear();
    assert!(log.is_empty());
    assert_eq!(log.errors().count(), 0);
}

#[test]
fn marks_and_measures_use_latest_mark() {
    let mut marks = PerformanceMarks::new();
    marks.mark("start", 0.0);
    marks.mark("render", 12.5);
    marks.mark("render", 20.0); // repeated: latest wins
    assert_eq!(marks.mark_named("render").unwrap().at_ms, 20.0);
    assert_eq!(marks.marks_named("render").len(), 2);
    assert_eq!(marks.duration_between("start", "render"), Some(20.0));
    assert_eq!(marks.duration_between("start", "nope"), None);

    let measure = marks.measure("boot", "start", "render").unwrap();
    assert_eq!(measure.duration_ms(), 20.0);
    assert!(marks.measure("bad", "start", "missing").is_none());
    assert_eq!(marks.measures().len(), 1);
    marks.measure_between("fetch", 30.0, 45.0);
    assert_eq!(marks.slowest_measures(1)[0].name, "boot");
    assert_eq!(marks.measures_named("fetch").len(), 1);
    assert!(marks.report_text().contains("measure boot: 20.0 ms"));
    assert_eq!(marks.clear_marks("render"), 2);
    assert_eq!(marks.clear_measures("fetch"), 1);
    marks.clear();
    assert_eq!(marks.report_text(), "(no marks or measures)");
}

#[test]
fn network_records_success_failure_and_summary() {
    let mut network = NetworkLog::new();
    network.record(
        RequestRecord::new("GET", "/api/todos", Some(200), 0.0, 12.0).with_sizes(None, Some(1024)),
    );
    network.record(RequestRecord::new(
        "POST",
        "/api/todos",
        Some(201),
        20.0,
        30.0,
    ));
    network.record(RequestRecord::new(
        "GET",
        "/api/missing",
        Some(404),
        60.0,
        8.0,
    ));
    network.record(
        RequestRecord::new("GET", "/api/down", None, 80.0, 50.0).with_error("connection reset"),
    );
    assert_eq!(network.len(), 4);
    assert_eq!(network.failed().len(), 2);
    assert_eq!(network.by_method("get").len(), 3);
    assert_eq!(network.by_min_status(400).len(), 1);
    assert_eq!(network.slowest(1)[0].url, "/api/down");

    let summary = network.summary();
    assert_eq!(summary.total, 4);
    assert_eq!(summary.succeeded, 2);
    assert_eq!(summary.failed, 2);
    assert_eq!(summary.avg_duration_ms, 25.0);
    assert_eq!(summary.max_duration_ms, 50.0);
    assert_eq!(summary.total_response_bytes, 1024);
    assert_eq!(summary.slowest_url.as_deref(), Some("/api/down"));

    let ok = network.records().next().unwrap();
    assert!(ok.is_success());
    assert_eq!(ok.ended_at_ms(), 12.0);
    assert_eq!(ok.format(), "GET /api/todos -> 200 in 12.0 ms");
    let failed = network.failed()[1];
    assert!(failed.is_error());
    assert!(failed.format().contains("failed: connection reset"));
    assert!(network.report_text().contains("4 requests, 2 ok, 2 failed"));
}

#[test]
fn network_log_is_bounded() {
    let mut network = NetworkLog::with_capacity(1);
    assert!(network.record(RequestRecord::new("GET", "/a", Some(200), 0.0, 1.0)));
    assert!(network.record(RequestRecord::new("GET", "/b", Some(200), 1.0, 1.0)));
    assert_eq!(network.len(), 1);
    assert_eq!(network.dropped(), 1);
    assert_eq!(network.records().next().unwrap().url, "/b");
    let mut zero = NetworkLog::with_capacity(0);
    assert!(!zero.record(RequestRecord::new("GET", "/a", Some(200), 0.0, 1.0)));
    assert_eq!(zero.summary().total, 0);
    assert_eq!(zero.report_text(), "(no requests recorded)");
}
