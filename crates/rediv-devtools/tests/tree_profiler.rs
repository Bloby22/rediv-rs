use rediv_devtools::{
    ComponentId, ComponentInfo, ComponentTree, NodeSnapshot, RenderEvent, RenderProfiler,
    RenderReason, Snapshot, TreeWarning,
};

fn sample_tree() -> ComponentTree {
    let mut tree = ComponentTree::new();
    assert!(tree.register(ComponentInfo::new(1, "App", None)));
    assert!(
        tree.register(
            ComponentInfo::new(2, "Header", Some(ComponentId(1)))
                .with_props(Snapshot::from_pairs([("title", "Hi")]))
        )
    );
    assert!(
        tree.register(
            ComponentInfo::new(3, "Counter", Some(ComponentId(1)))
                .with_key("main")
                .with_state(Snapshot::from_pairs([("count", "3")]))
        )
    );
    assert!(tree.register(ComponentInfo::new(4, "Button", Some(ComponentId(3)))));
    tree
}

#[test]
fn register_rejects_duplicate_ids_and_update_replaces() {
    let mut tree = sample_tree();
    assert!(!tree.register(ComponentInfo::new(2, "Other", None)));
    assert_eq!(tree.get(ComponentId(2)).unwrap().name, "Header");
    assert!(tree.update(ComponentInfo::new(2, "TopBar", Some(ComponentId(1)))));
    assert_eq!(tree.get(ComponentId(2)).unwrap().name, "TopBar");
    assert!(!tree.update(ComponentInfo::new(99, "Ghost", None)));
    // upsert: existing -> true, new -> false
    assert!(tree.upsert(ComponentInfo::new(2, "Header", Some(ComponentId(1)))));
    assert!(!tree.upsert(ComponentInfo::new(5, "Footer", Some(ComponentId(1)))));
    assert_eq!(tree.len(), 5);
}

#[test]
fn traversal_children_ancestors_and_depth() {
    let tree = sample_tree();
    let names: Vec<&str> = tree.traversal().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["App", "Header", "Counter", "Button"]);
    let children: Vec<&str> = tree
        .children_of(ComponentId(1))
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(children, ["Header", "Counter"]);
    let ancestors: Vec<&str> = tree
        .ancestors(ComponentId(4))
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(ancestors, ["Counter", "App"]);
    assert_eq!(tree.depth(ComponentId(4)), Some(2));
    assert_eq!(tree.depth(ComponentId(1)), Some(0));
    assert_eq!(tree.depth(ComponentId(99)), None);
    let descendants: Vec<&str> = tree
        .descendants(ComponentId(1))
        .iter()
        .map(|c| c.name.as_str())
        .collect();
    assert_eq!(descendants, ["Header", "Counter", "Button"]);
    assert_eq!(tree.roots().len(), 1);
    assert_eq!(tree.parent_of(ComponentId(3)).unwrap().name, "App");
}

#[test]
fn find_search_and_count_by_name() {
    let mut tree = sample_tree();
    tree.register(ComponentInfo::new(5, "Button", Some(ComponentId(2))));
    tree.register(ComponentInfo::new(6, "buttonGroup", Some(ComponentId(1))));
    assert_eq!(tree.find_by_name("Button").len(), 2);
    assert_eq!(
        tree.find_first_by_name("Button").unwrap().id,
        ComponentId(4)
    );
    assert!(tree.find_first_by_name("Nope").is_none());
    assert_eq!(tree.search("button").len(), 3);
    let counts = tree.count_by_name();
    assert_eq!(counts[0], ("Button".to_string(), 2));
}

#[test]
fn unregister_removes_whole_subtree() {
    let mut tree = sample_tree();
    assert_eq!(tree.unregister(ComponentId(3)), 2); // Counter + Button
    assert_eq!(tree.len(), 2);
    assert!(!tree.contains(ComponentId(4)));
    assert_eq!(tree.unregister(ComponentId(3)), 0);
    assert_eq!(tree.unregister(ComponentId(1)), 2);
    assert!(tree.is_empty());
}

#[test]
fn update_props_and_state_snapshots() {
    let mut tree = sample_tree();
    assert!(tree.update_state(
        ComponentId(3),
        Snapshot::from_pairs([("count", "4"), ("open", "true")])
    ));
    let counter = tree.get(ComponentId(3)).unwrap();
    assert_eq!(counter.state.get("count"), Some("4"));
    assert!(tree.update_props(ComponentId(3), Snapshot::from_pairs([("start", "0")])));
    assert!(!tree.update_props(ComponentId(99), Snapshot::new()));
    assert!(!tree.update_state(ComponentId(99), Snapshot::new()));
}

#[test]
fn warnings_for_duplicate_and_missing_keys() {
    let mut tree = ComponentTree::new();
    tree.register(ComponentInfo::new(1, "List", None));
    tree.register(
        ComponentInfo::new(2, "Row", Some(ComponentId(1)))
            .with_key("a")
            .in_list(true),
    );
    tree.register(
        ComponentInfo::new(3, "Row", Some(ComponentId(1)))
            .with_key("a")
            .in_list(true),
    );
    tree.register(ComponentInfo::new(4, "Row", Some(ComponentId(1))).in_list(true));
    // Same key under a different parent is fine.
    tree.register(ComponentInfo::new(5, "OtherList", None));
    tree.register(
        ComponentInfo::new(6, "Row", Some(ComponentId(5)))
            .with_key("a")
            .in_list(true),
    );
    let warnings = tree.warnings();
    assert_eq!(warnings.len(), 2);
    assert!(matches!(
        &warnings[0],
        TreeWarning::DuplicateKey { key, ids, .. } if key == "a" && ids.len() == 2
    ));
    assert!(matches!(
        &warnings[1],
        TreeWarning::MissingKey { id, .. } if *id == ComponentId(4)
    ));
    assert!(warnings[0].to_string().contains("duplicate key"));
}

#[test]
fn warnings_for_orphans_and_cycles_do_not_hang_traversal() {
    let mut tree = ComponentTree::new();
    tree.register(ComponentInfo::new(1, "Orphan", Some(ComponentId(99))));
    tree.register(ComponentInfo::new(2, "A", Some(ComponentId(3))));
    tree.register(ComponentInfo::new(3, "B", Some(ComponentId(2))));
    let warnings = tree.warnings();
    assert!(
        warnings
            .iter()
            .any(|w| matches!(w, TreeWarning::OrphanParent { .. }))
    );
    assert_eq!(
        warnings
            .iter()
            .filter(|w| matches!(w, TreeWarning::ParentCycle { .. }))
            .count(),
        2
    );
    // Orphan counts as a root; cycle members still show up once.
    assert_eq!(tree.traversal().len(), 3);
    assert!(tree.pretty_print().contains("Orphan"));
    assert_eq!(tree.ancestors(ComponentId(2)).len(), 1);
}

#[test]
fn pretty_print_shows_key_props_and_state() {
    let tree = sample_tree();
    let printed = tree.pretty_print();
    assert!(printed.starts_with("App (#1)"));
    assert!(printed.contains("  Header (#2) props={title=Hi}"));
    assert!(printed.contains("  Counter (#3) key=\"main\" state={count=3}"));
    assert!(printed.contains("    Button (#4)"));
    assert_eq!(
        ComponentTree::new().pretty_print(),
        "(no components registered)"
    );
}

#[test]
fn node_snapshot_counts_search_and_conversion() {
    let node = NodeSnapshot::new("element", "div")
        .with_attributes(Snapshot::from_pairs([("class", "app")]))
        .with_child(
            NodeSnapshot::new("element", "span").with_child(NodeSnapshot::new("text", "hi")),
        )
        .with_child(
            NodeSnapshot::new("element", "span")
                .with_key("second")
                .with_child(NodeSnapshot::new("text", "bye")),
        );
    assert_eq!(node.node_count(), 5);
    assert_eq!(node.max_depth(), 2);
    assert_eq!(node.find_by_label("span").len(), 2);
    assert!(
        node.pretty_print()
            .contains("span [element] key=\"second\"")
    );

    let tree = node.to_component_tree();
    assert_eq!(tree.len(), 5);
    assert_eq!(tree.get(ComponentId(1)).unwrap().name, "div");
    assert_eq!(
        tree.get(ComponentId(1)).unwrap().props.get("class"),
        Some("app")
    );
    assert_eq!(tree.find_by_name("span").len(), 2);
    assert!(tree.warnings().is_empty());
}

#[test]
fn snapshot_set_get_remove_and_inline_format() {
    let mut snapshot = Snapshot::from_pairs([("a", "1"), ("b", "2"), ("a", "3")]);
    assert_eq!(snapshot.len(), 2);
    assert_eq!(snapshot.get("a"), Some("3"));
    assert_eq!(snapshot.keys(), ["a", "b"]);
    assert_eq!(snapshot.set("b", "4"), Some("2".to_string()));
    assert_eq!(snapshot.set("c", "5"), None);
    assert_eq!(snapshot.format_inline(), "{a=3, b=4, c=5}");
    assert_eq!(snapshot.remove("b"), Some("4".to_string()));
    assert_eq!(snapshot.remove("b"), None);
    assert!(snapshot.contains("a"));
    assert_eq!(Snapshot::new().format_inline(), "{}");
    let collected: Snapshot = [("x", "1")].into_iter().collect();
    assert_eq!(collected.get("x"), Some("1"));
}

#[test]
fn profiler_aggregates_per_component() {
    let mut profiler = RenderProfiler::new();
    profiler.record_render("Counter", 0.0, 2.5, RenderReason::Mount);
    profiler.record_render("Counter", 10.0, 11.5, RenderReason::State);
    profiler.record_render("Counter", 20.0, 24.0, RenderReason::Parent);
    profiler.record_render("Header", 0.0, 1.0, RenderReason::Mount);

    let stats = profiler.stats_for("Counter").unwrap();
    assert_eq!(stats.count, 3);
    assert_eq!(stats.total_ms, 8.0);
    assert_eq!(stats.max_ms, 4.0);
    assert_eq!(stats.min_ms, 1.5);
    assert_eq!(stats.last_ms, 4.0);
    assert_eq!(stats.last_render_at_ms, 20.0);
    assert_eq!(stats.mounts, 1);
    assert_eq!(stats.updates, 2);
    assert!((stats.avg_ms() - 8.0 / 3.0).abs() < 1e-9);
    assert!(profiler.stats_for("Nope").is_none());
    assert_eq!(profiler.total_renders(), 4);
    assert_eq!(profiler.total_time_ms(), 9.0);
    assert_eq!(profiler.slowest(1)[0].name, "Counter");
    assert_eq!(profiler.all_stats().len(), 2);
    assert_eq!(profiler.slowest_event().unwrap().name, "Counter");
    assert_eq!(
        profiler.count_by_reason(),
        vec![
            (RenderReason::Mount, 2),
            (RenderReason::Parent, 1),
            (RenderReason::State, 1),
        ]
    );
}

#[test]
fn profiler_budget_warnings_and_reset() {
    let mut profiler = RenderProfiler::new();
    profiler.set_budget_ms(Some(2.0));
    profiler.record_render("Fast", 0.0, 1.0, RenderReason::Update);
    profiler.record_render("Slow", 0.0, 5.0, RenderReason::Update);
    let warnings = profiler.budget_warnings();
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].event.name, "Slow");
    assert_eq!(warnings[0].over_by_ms(), 3.0);
    assert!(warnings[0].to_string().contains("over by 3.00 ms"));
    assert_eq!(profiler.events_over_budget(0.5).len(), 2);
    profiler.set_budget_ms(None);
    assert!(profiler.budget_warnings().is_empty());
    profiler.reset();
    assert!(profiler.is_empty());
    assert_eq!(profiler.report_text(), "(no renders recorded)");
}

#[test]
fn profiler_ring_drops_oldest_and_clamps_bad_intervals() {
    let mut profiler = RenderProfiler::with_capacity(2);
    profiler.record_render("A", 0.0, 1.0, RenderReason::Mount);
    profiler.record_render("B", 0.0, 1.0, RenderReason::Mount);
    profiler.record_render("C", 5.0, 4.0, RenderReason::Update); // backwards
    assert_eq!(profiler.len(), 2);
    assert_eq!(profiler.dropped(), 1);
    assert!(profiler.stats_for("A").is_none());
    assert_eq!(profiler.stats_for("C").unwrap().total_ms, 0.0);

    let mut zero = RenderProfiler::with_capacity(0);
    assert_eq!(zero.record_render("X", 0.0, 3.0, RenderReason::Mount), 3.0);
    assert!(zero.is_empty());
    assert_eq!(zero.dropped(), 1);
}

#[test]
fn profiler_flamegraph_and_report_text() {
    let mut profiler = RenderProfiler::new();
    profiler.record(RenderEvent::new("App", 0.0, 10.0, RenderReason::Mount));
    profiler.record(
        RenderEvent::new("Counter", 1.0, 6.0, RenderReason::Mount)
            .with_id(ComponentId(2))
            .with_depth(1),
    );
    let flame = profiler.flamegraph_text();
    let lines: Vec<&str> = flame.lines().collect();
    assert!(lines[0].starts_with("App [mount] "));
    assert!(lines[0].contains(&"#".repeat(40)));
    assert!(lines[1].starts_with("  Counter [mount] "));
    assert!(lines[1].contains(&"#".repeat(20)));
    assert!(lines[1].ends_with("5.00 ms"));
    let report = profiler.report_text();
    assert!(report.contains("2 renders, 15.0 ms total"));
    assert!(report.contains("App: 1 renders (1 mounts, 0 updates)"));
}
