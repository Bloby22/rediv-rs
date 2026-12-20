use rediv_devtools::{
    ComponentId, ComponentInfo, Devtools, DevtoolsConfig, ErrorRecord, LogLevel, RenderReason,
    RequestRecord, Snapshot, format_duration_ms, global, html_escape, json_escape,
};

fn session() -> Devtools {
    let mut devtools = Devtools::with_config(DevtoolsConfig {
        render_budget_ms: Some(2.0),
        ..DevtoolsConfig::default()
    });
    devtools.register_component(ComponentInfo::new(1, "App", None));
    devtools.register_component(
        ComponentInfo::new(2, "Counter", Some(ComponentId(1)))
            .with_state(Snapshot::from_pairs([("count", "1")])),
    );
    devtools.record_render("Counter", 0.0, 5.0, RenderReason::Mount);
    devtools.record_state("counter", Snapshot::from_pairs([("count", "1")]), 5.0);
    devtools.log_entry(LogLevel::Warn, "render", "slow <render> & \"quoted\"", 5.0);
    devtools.mark("start", 0.0);
    devtools.mark("ready", 25.0);
    devtools.measure("boot", "start", "ready");
    devtools.record_request(RequestRecord::new("GET", "/api", Some(200), 0.0, 9.0));
    devtools
}

#[test]
fn summary_counts_everything() {
    let summary = session().summary();
    assert!(summary.enabled);
    assert_eq!(summary.components, 2);
    assert_eq!(summary.renders, 1);
    assert_eq!(summary.render_total_ms, 5.0);
    assert_eq!(summary.budget_warnings, 1);
    assert_eq!(summary.state_records, 1);
    assert_eq!(summary.log_entries, 1);
    assert_eq!(summary.warnings_and_errors, 1);
    assert_eq!(summary.requests, 1);
    assert_eq!(summary.failed_requests, 0);
    assert_eq!(summary.marks, 2);
    assert_eq!(summary.measures, 1);
}

#[test]
fn disabled_session_records_nothing_but_keeps_data() {
    let mut devtools = session();
    devtools.disable();
    assert!(!devtools.is_enabled());
    assert!(!devtools.register_component(ComponentInfo::new(3, "Late", None)));
    assert_eq!(devtools.unregister_component(ComponentId(2)), 0);
    assert_eq!(
        devtools.record_render("Counter", 10.0, 11.0, RenderReason::State),
        None
    );
    assert_eq!(
        devtools.record_state("counter", Snapshot::new(), 10.0),
        None
    );
    assert_eq!(devtools.log_entry(LogLevel::Info, "x", "y", 10.0), None);
    assert!(!devtools.mark("late", 10.0));
    assert_eq!(devtools.measure("x", "start", "ready"), None);
    assert!(!devtools.record_request(RequestRecord::new("GET", "/x", Some(200), 0.0, 1.0)));
    devtools.record_error(ErrorRecord::new("boom", 10.0));
    // Previously recorded data is untouched and still exportable.
    let summary = devtools.summary();
    assert_eq!(summary.components, 2);
    assert_eq!(summary.renders, 1);
    assert_eq!(summary.errors, 0);
    assert!(devtools.report_text().contains("enabled: false"));
    devtools.enable();
    assert!(devtools.register_component(ComponentInfo::new(3, "Late", None)));
}

#[test]
fn reset_clears_collectors_but_keeps_enabled_flag() {
    let mut devtools = session();
    devtools.reset();
    let summary = devtools.summary();
    assert!(summary.enabled);
    assert_eq!(summary.components, 0);
    assert_eq!(summary.renders, 0);
    assert_eq!(summary.log_entries, 0);
    assert_eq!(summary.requests, 0);
}

#[test]
fn text_report_has_all_sections() {
    let report = session().report_text();
    for section in [
        "rediv-devtools session",
        "== Component tree ==",
        "Counter (#2)",
        "== Renders ==",
        "budget: Counter rendered in 5.00 ms",
        "-- flamegraph --",
        "== State ==",
        "== Log ==",
        "== Marks & measures ==",
        "measure boot: 25.0 ms",
        "== Network ==",
        "GET /api -> 200",
    ] {
        assert!(
            report.contains(section),
            "missing {section:?} in:\n{report}"
        );
    }
}

#[test]
fn json_report_is_escaped_and_structured() {
    let json = session().report_json();
    assert!(json.starts_with("{\"enabled\":true,"));
    assert!(json.contains("\"components\":2"));
    assert!(json.contains("\"name\":\"Counter\""));
    assert!(json.contains("\"parent\":1"));
    assert!(json.contains("\"state\":{\"count\":\"1\"}"));
    assert!(json.contains("\"reason\":\"mount\""));
    assert!(json.contains("\"duration_ms\":5"));
    // The log message's quotes are escaped, not raw.
    assert!(json.contains("slow <render> & \\\"quoted\\\""));
    assert!(json.contains("\"url\":\"/api\""));
    assert!(json.ends_with("]}"));
}

#[test]
fn json_escape_handles_control_characters() {
    assert_eq!(json_escape("a\"b\\c"), "a\\\"b\\\\c");
    assert_eq!(json_escape("line\nbreak\ttab"), "line\\nbreak\\ttab");
    assert_eq!(json_escape("bell\u{07}"), "bell\\u0007");
    assert_eq!(json_escape("čau"), "čau");
}

#[test]
fn overlay_html_is_self_contained_and_escaped() {
    let html = session().overlay_html();
    assert!(html.starts_with("<style>"));
    assert!(html.contains("class=\"rediv-devtools\""));
    assert!(html.contains("2 components"));
    assert!(html.contains("<summary>Component tree</summary>"));
    assert!(html.contains("<summary>Warnings (1)</summary>"));
    // Recorded text is escaped: no raw injected markup from the log.
    assert!(html.contains("slow &lt;render&gt; &amp; &quot;quoted&quot;"));
    assert!(!html.contains("slow <render>"));
    assert_eq!(
        html_escape("<a href=\"x\">'&'</a>"),
        "&lt;a href=&quot;x&quot;&gt;&#39;&amp;&#39;&lt;/a&gt;"
    );
}

#[test]
fn format_duration_scales_units() {
    assert_eq!(format_duration_ms(0.42), "0.42 ms");
    assert_eq!(format_duration_ms(12.34), "12.3 ms");
    assert_eq!(format_duration_ms(1500.0), "1.50 s");
    assert_eq!(format_duration_ms(f64::NAN), "0.00 ms");
    assert_eq!(format_duration_ms(-5.0), "0.00 ms");
}

#[test]
fn global_session_records_and_reports() {
    // Tests in this binary run on separate threads, and the global is
    // thread-local, so this cannot race the other tests.
    global::reset();
    global::enable();
    assert!(global::is_enabled());
    assert!(global::register_component(ComponentInfo::new(
        1, "App", None
    )));
    assert_eq!(
        global::record_render("App", 0.0, 3.0, RenderReason::Mount),
        Some(3.0)
    );
    global::info("action", "started", 3.0);
    global::mark("start", 0.0);
    global::mark("ready", 10.0);
    assert_eq!(global::measure("boot", "start", "ready"), Some(10.0));
    assert!(global::record_request(RequestRecord::new(
        "GET",
        "/api",
        Some(200),
        0.0,
        4.0
    )));
    assert!(global::report_text().contains("App (#1)"));
    assert!(global::report_json().contains("\"App\""));
    assert!(global::overlay_html().contains("rediv-devtools"));
    global::with(|session| assert_eq!(session.summary().renders, 1));

    global::disable();
    assert!(!global::is_enabled());
    assert_eq!(
        global::record_render("App", 5.0, 6.0, RenderReason::Update),
        None
    );
    global::reset();
    global::with(|session| assert_eq!(session.summary().components, 0));
}
