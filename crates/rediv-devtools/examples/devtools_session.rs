//! A simulated app session recorded with rediv-devtools, printed as
//! a text report, JSON and an HTML overlay.
//!
//! Run with `cargo run -p rediv-devtools --example devtools_session`.
//! Timestamps are a fake clock (injected milliseconds); in a browser
//! app they would come from `performance.now()`.

use rediv_devtools::{
    ComponentId, ComponentInfo, Devtools, DevtoolsConfig, LogLevel, RenderEvent, RenderReason,
    RequestRecord, Snapshot,
};

fn main() {
    let mut devtools = Devtools::with_config(DevtoolsConfig {
        render_budget_ms: Some(4.0),
        ..DevtoolsConfig::default()
    });

    // App mounts: App > Header, Counter, and a keyed todo list.
    devtools.mark("app-start", 0.0);
    devtools.register_component(ComponentInfo::new(1, "App", None).mounted_at(0.0));
    devtools.register_component(
        ComponentInfo::new(2, "Header", Some(ComponentId(1)))
            .with_props(Snapshot::from_pairs([("title", "Todos")])),
    );
    devtools.register_component(
        ComponentInfo::new(3, "Counter", Some(ComponentId(1)))
            .with_state(Snapshot::from_pairs([("count", "0")])),
    );
    devtools.register_component(ComponentInfo::new(4, "TodoList", Some(ComponentId(1))));
    for (index, label) in ["buy milk", "write tests", "ship it"].iter().enumerate() {
        devtools.register_component(
            ComponentInfo::new(10 + index as u64, "TodoRow", Some(ComponentId(4)))
                .with_key(label.replace(' ', "-"))
                .in_list(true)
                .with_props(Snapshot::from_pairs([("label", *label), ("done", "false")])),
        );
    }
    // One row forgot its key — the tree warnings will say so.
    devtools.register_component(
        ComponentInfo::new(13, "TodoRow", Some(ComponentId(4)))
            .in_list(true)
            .with_props(Snapshot::from_pairs([("label", "oops")])),
    );

    // First renders (Counter is slow enough to blow the 4 ms budget).
    devtools.record_render_event(
        RenderEvent::new("App", 0.0, 9.0, RenderReason::Mount).with_id(ComponentId(1)),
    );
    devtools.record_render_event(
        RenderEvent::new("Counter", 1.0, 7.5, RenderReason::Mount)
            .with_id(ComponentId(3))
            .with_depth(1),
    );
    devtools.record_render("TodoList", 2.0, 4.0, RenderReason::Mount);
    devtools.mark("first-render", 9.0);
    let boot_ms = devtools.measure("time-to-first-render", "app-start", "first-render");
    println!("time to first render: {boot_ms:?} ms\n");

    // User clicks increment twice; state snapshots show the diff.
    for (count, at_ms) in [(1, 120.0), (2, 240.0)] {
        devtools.log_entry(LogLevel::Info, "action", "increment", at_ms);
        devtools.record_render("Counter", at_ms, at_ms + 1.5, RenderReason::State);
        devtools.record_state(
            "counter",
            Snapshot::from_pairs([("count", count.to_string().as_str())]),
            at_ms + 1.5,
        );
        devtools.tree_mut().update_state(
            ComponentId(3),
            Snapshot::from_pairs([("count", count.to_string().as_str())]),
        );
    }
    if let Some(diff) = devtools.state().diff_latest("counter") {
        println!("last counter change:\n{diff}\n");
    }

    // A fetch and a failure.
    devtools.record_request(
        RequestRecord::new("GET", "/api/todos", Some(200), 300.0, 42.0)
            .with_sizes(None, Some(2048)),
    );
    devtools.record_request(RequestRecord::new(
        "GET",
        "/api/user",
        Some(500),
        350.0,
        18.0,
    ));
    devtools.log_entry(LogLevel::Error, "fetch", "GET /api/user -> 500", 368.0);

    println!("{}", devtools.report_text());
    println!("JSON ({} bytes):", devtools.report_json().len());
    println!("{}\n", devtools.report_json());
    println!("overlay HTML: {} bytes", devtools.overlay_html().len());

    // Production mode: recording is a no-op, reports still work.
    devtools.disable();
    let recorded = devtools.record_render("Counter", 400.0, 401.0, RenderReason::State);
    println!("render recorded while disabled: {recorded:?}");
}
