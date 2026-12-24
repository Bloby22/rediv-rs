use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rediv_router::{
    ActiveMatch, BuildError, GuardDecision, HistoryAction, Location, MemoryHistory, OnceResolution,
    Params, Pattern, PatternError, Query, Resolution, RouteGroup, Router, build_url, is_active,
    is_external_url, is_pattern_active, percent_decode, percent_encode,
};

// ---------- percent coding, query, location ----------

#[test]
fn percent_coding_round_trips_and_is_forgiving() {
    assert_eq!(percent_encode("a b/c?d#e&f=g"), "a%20b%2Fc%3Fd%23e%26f%3Dg");
    assert_eq!(percent_encode("Az09-._~"), "Az09-._~");
    assert_eq!(percent_decode("a%20b%2fc"), "a b/c");
    assert_eq!(percent_decode("100%+sure"), "100%+sure"); // path: + is literal
    assert_eq!(percent_decode("%zz%2"), "%zz%2"); // invalid sequences stay
    assert_eq!(percent_decode("%C4%8D"), "č");
    assert_eq!(percent_decode("%FF"), "\u{FFFD}"); // invalid UTF-8, lossy
}

#[test]
fn query_parsing_keeps_repeated_keys_and_decodes() {
    let query = Query::parse_query("?tag=rust&tag=wasm&q=a+b%20c&flag&empty=&x=1&&");
    assert_eq!(query.get("tag"), Some("rust"));
    assert_eq!(query.get_all("tag").collect::<Vec<_>>(), ["rust", "wasm"]);
    assert_eq!(query.get("q"), Some("a b c"));
    assert_eq!(query.get("flag"), Some(""));
    assert_eq!(query.get("empty"), Some(""));
    assert_eq!(query.len(), 6);
    assert!(query.contains("flag"));
    assert_eq!(query.get("missing"), None);
    assert_eq!(
        query.to_query_string(),
        "tag=rust&tag=wasm&q=a%20b%20c&flag=&empty=&x=1"
    );
    assert!(Query::parse_query("").is_empty());
    assert!(Query::parse_query("?").is_empty());
}

#[test]
fn query_mutation_set_push_remove() {
    let mut query = Query::parse_query("a=1&b=2&a=3");
    query.set("a", "9");
    assert_eq!(query.to_query_string(), "a=9&b=2");
    query.push("a", "10");
    assert_eq!(query.get_all("a").collect::<Vec<_>>(), ["9", "10"]);
    assert_eq!(query.remove("a"), 2);
    assert_eq!(query.to_query_string(), "b=2");
    query.set("c", "4");
    assert_eq!(query.to_query_string(), "b=2&c=4");
    assert_eq!(&query["b"], "2");
}

#[test]
fn location_parsing_and_display_round_trip() {
    let location = Location::parse("/users/42?tab=posts#top%20section");
    assert_eq!(location.path, "/users/42");
    assert_eq!(location.query.get("tab"), Some("posts"));
    assert_eq!(location.fragment.as_deref(), Some("top section"));
    assert_eq!(location.to_string(), "/users/42?tab=posts#top%20section");

    assert_eq!(Location::parse("").path, "/");
    assert_eq!(Location::parse("users").path, "/users");
    assert_eq!(Location::parse("?a=1").path, "/");
    assert_eq!(Location::parse("/page#").fragment.as_deref(), Some(""));
    assert_eq!(Location::parse("/page").fragment, None);
    // A full URL drops scheme and authority.
    assert_eq!(
        Location::parse("https://example.com/a/b?x=1").to_string(),
        "/a/b?x=1"
    );
    assert_eq!(Location::parse("https://example.com").path, "/");
    assert_eq!(
        Location::parse("/users/a%20b/").segments(),
        ["users", "a b"]
    );
    assert!(Location::parse("/").segments().is_empty());
}

#[test]
fn external_url_detection() {
    assert!(is_external_url("https://example.com/x"));
    assert!(is_external_url("mailto:a@example.com"));
    assert!(is_external_url("tel:+420123456789"));
    assert!(is_external_url("//example.com/x"));
    assert!(!is_external_url("/users/42"));
    assert!(!is_external_url("users/42"));
    assert!(!is_external_url("#top"));
    assert!(!is_external_url(""));
    assert!(!is_external_url("/path:with-colon"));
}

// ---------- patterns ----------

#[test]
fn pattern_parsing_normalises_and_validates() {
    assert_eq!(
        Pattern::parse("users/:id/").unwrap().to_string(),
        "/users/:id"
    );
    assert_eq!(Pattern::parse("").unwrap().to_string(), "/");
    assert_eq!(Pattern::parse("/").unwrap().to_string(), "/");
    assert!(Pattern::parse("/").unwrap().is_root());
    assert_eq!(
        Pattern::parse("/orgs/:org/members/:id")
            .unwrap()
            .param_names(),
        ["org", "id"]
    );
    assert!(Pattern::parse("/files/*rest").unwrap().has_wildcard());

    assert_eq!(
        Pattern::parse("/a//b"),
        Err(PatternError::EmptySegment {
            pattern: "/a//b".into()
        })
    );
    assert!(matches!(
        Pattern::parse("/users/:"),
        Err(PatternError::InvalidName { .. })
    ));
    assert!(matches!(
        Pattern::parse("/users/:1id"),
        Err(PatternError::InvalidName { .. })
    ));
    assert!(matches!(
        Pattern::parse("/files/*rest/more"),
        Err(PatternError::WildcardNotLast { .. })
    ));
    assert_eq!(
        Pattern::parse("/:id/:id"),
        Err(PatternError::DuplicateName {
            pattern: "/:id/:id".into(),
            name: "id".into()
        })
    );
}

#[test]
fn pattern_matching_static_param_wildcard() {
    let user = Pattern::parse("/users/:id").unwrap();
    assert_eq!(&user.match_path("/users/42").unwrap()["id"], "42");
    assert_eq!(&user.match_path("/users/42/").unwrap()["id"], "42");
    assert!(user.match_path("/users").is_none());
    assert!(user.match_path("/users/42/posts").is_none());
    assert!(user.match_path("/groups/42").is_none());
    // Query and fragment do not affect matching.
    assert_eq!(&user.match_path("/users/42?tab=x#top").unwrap()["id"], "42");

    let files = Pattern::parse("/files/*rest").unwrap();
    assert_eq!(
        &files.match_path("/files/a/b.txt").unwrap()["rest"],
        "a/b.txt"
    );
    assert_eq!(&files.match_path("/files").unwrap()["rest"], "");
    assert_eq!(&files.match_path("/files/").unwrap()["rest"], "");
    assert!(files.match_path("/other/a").is_none());

    let unnamed = Pattern::parse("/files/*").unwrap();
    assert_eq!(&unnamed.match_path("/files/a").unwrap()["*"], "a");

    let root = Pattern::parse("/").unwrap();
    assert!(root.matches("/"));
    assert!(root.matches(""));
    assert!(!root.matches("/a"));
}

#[test]
fn pattern_matching_decodes_segments_after_splitting() {
    let pattern = Pattern::parse("/users/:name").unwrap();
    assert_eq!(&pattern.match_path("/users/a%20b").unwrap()["name"], "a b");
    // %2F stays inside one segment instead of becoming a separator.
    assert_eq!(&pattern.match_path("/users/a%2Fb").unwrap()["name"], "a/b");
    // Static segments compare decoded, either spelling in the pattern.
    assert!(Pattern::parse("/a b").unwrap().matches("/a%20b"));
    assert!(Pattern::parse("/a%20b").unwrap().matches("/a b"));
    // Wildcard pieces decode individually.
    let files = Pattern::parse("/files/*rest").unwrap();
    assert_eq!(
        &files.match_path("/files/a%20b/c").unwrap()["rest"],
        "a b/c"
    );
}

#[test]
fn pattern_building_encodes_and_reports_missing() {
    let pattern = Pattern::parse("/users/:id/files/*rest").unwrap();
    let params: Params = [("id", "a/b c"), ("rest", "docs/my file.pdf")].into();
    assert_eq!(
        pattern.build(&params).unwrap(),
        "/users/a%2Fb%20c/files/docs/my%20file.pdf"
    );
    // Extra parameters are ignored; a missing wildcard builds empty.
    let params: Params = [("id", "42"), ("extra", "x")].into();
    assert_eq!(pattern.build(&params).unwrap(), "/users/42/files");
    assert_eq!(
        pattern.build(&Params::new()),
        Err(BuildError::MissingParam { name: "id".into() })
    );
    assert_eq!(
        Pattern::parse("/").unwrap().build(&Params::new()).unwrap(),
        "/"
    );

    let mut query = Query::new();
    query.push("q", "a b");
    query.push("tag", "x");
    query.push("tag", "y");
    assert_eq!(
        build_url("/users/:id", [("id", "42")], &query, Some("top")).unwrap(),
        "/users/42?q=a%20b&tag=x&tag=y#top"
    );
    assert!(build_url("/users/:id", Params::new(), &Query::new(), None).is_err());
    assert!(build_url("/a//b", Params::new(), &Query::new(), None).is_err());
}

// ---------- router matching ----------

#[test]
fn specificity_beats_registration_order() {
    let mut router = Router::new();
    router.route("/*rest", "wildcard").unwrap();
    router.route("/users/:id", "param").unwrap();
    router.route("/users/new", "static").unwrap();
    router.route("/users", "list").unwrap();
    router.route("/", "root").unwrap();

    assert_eq!(router.match_path("/users/new").unwrap().value, &"static");
    assert_eq!(router.match_path("/users/42").unwrap().value, &"param");
    assert_eq!(router.match_path("/users").unwrap().value, &"list");
    assert_eq!(router.match_path("/").unwrap().value, &"root");
    assert_eq!(
        router.match_path("/anything/else").unwrap().value,
        &"wildcard"
    );

    // First differing segment decides, even if later segments differ
    // the other way.
    let mut router = Router::new();
    router.route("/:a/b", "param-first").unwrap();
    router.route("/x/:c", "static-first").unwrap();
    assert_eq!(router.match_path("/x/b").unwrap().value, &"static-first");

    // An exact end beats a wildcard that captures nothing.
    let mut router = Router::new();
    router.route("/files/*rest", "wild").unwrap();
    router.route("/files", "exact").unwrap();
    assert_eq!(router.match_path("/files").unwrap().value, &"exact");
    assert_eq!(router.match_path("/files/a").unwrap().value, &"wild");
}

#[test]
fn exact_ties_keep_registration_order() {
    let mut router = Router::new();
    router.route("/users/:id", "first").unwrap();
    router.route("/users/:name", "second").unwrap();
    let matched = router.match_path("/users/42").unwrap();
    assert_eq!(matched.value, &"first");
    assert_eq!(matched.param("id"), Some("42"));
}

#[test]
fn matched_carries_params_query_and_fragment() {
    let mut router = Router::new();
    router.route("/users/:id", "user").unwrap();
    let matched = router.match_path("/users/42?tab=a&tab=b#top").unwrap();
    assert_eq!(matched.param("id"), Some("42"));
    assert_eq!(
        matched.query().get_all("tab").collect::<Vec<_>>(),
        ["a", "b"]
    );
    assert_eq!(matched.fragment(), Some("top"));
    assert_eq!(matched.pattern.to_string(), "/users/:id");
    assert!(router.match_path("/nope").is_none());
}

#[test]
fn nested_groups_capture_prefix_params_and_guard() {
    let mut router = Router::new();
    let mut orgs = RouteGroup::new("/orgs/:org").unwrap();
    orgs.guard(|ctx| {
        if ctx.param("org") == Some("blocked") {
            GuardDecision::block_with("org suspended")
        } else {
            GuardDecision::allow()
        }
    });
    orgs.route("/", "org-home").unwrap();
    orgs.route("/members/:id", "member").unwrap();
    router.mount(orgs);

    let matched = router.match_path("/orgs/acme/members/7").unwrap();
    assert_eq!(matched.value, &"member");
    assert_eq!(matched.param("org"), Some("acme"));
    assert_eq!(matched.param("id"), Some("7"));
    assert_eq!(router.match_path("/orgs/acme").unwrap().value, &"org-home");

    match router.resolve("/orgs/blocked/members/7") {
        Resolution::Blocked { reason, .. } => {
            assert_eq!(reason.as_deref(), Some("org suspended"));
        }
        other => panic!("expected blocked, got {other:?}"),
    }

    assert!(matches!(
        RouteGroup::<&str>::new("/files/*rest"),
        Err(PatternError::WildcardInPrefix { .. })
    ));
    // Duplicate capture across the join is rejected at registration.
    let mut group = RouteGroup::new("/orgs/:id").unwrap();
    assert!(matches!(
        group.route("/members/:id", "x"),
        Err(PatternError::DuplicateName { .. })
    ));
}

#[test]
fn nest_mounts_a_router_under_a_prefix() {
    let mut inner = Router::new();
    inner.before_each(|_| GuardDecision::allow());
    inner.route("/panel", "panel").unwrap();
    inner.route("/users/:id", "user").unwrap();

    let mut router = Router::new();
    router.route("/", "home").unwrap();
    router.nest("/admin", inner).unwrap();

    assert_eq!(router.match_path("/admin/panel").unwrap().value, &"panel");
    let matched = router.match_path("/admin/users/9").unwrap();
    assert_eq!(matched.param("id"), Some("9"));
    assert!(router.match_path("/panel").is_none());
    assert!(router.nest("/files/*rest", Router::<&str>::new()).is_err());
}

// ---------- guards and redirects ----------

#[test]
fn guards_allow_block_and_redirect_once() {
    let logged_in = Rc::new(Cell::new(false));
    let mut router = Router::new();
    router.route("/login", "login").unwrap();
    let flag = Rc::clone(&logged_in);
    router.route("/admin", "admin").unwrap().guard(move |_| {
        if flag.get() {
            GuardDecision::allow()
        } else {
            GuardDecision::redirect("/login")
        }
    });
    router
        .route("/secret", "secret")
        .unwrap()
        .guard(|_| GuardDecision::block());

    match router.resolve_once("/admin") {
        OnceResolution::Redirect { to, from } => {
            assert_eq!(to, "/login");
            assert_eq!(from.path, "/admin");
        }
        other => panic!("expected redirect, got {other:?}"),
    }
    logged_in.set(true);
    assert!(matches!(
        router.resolve_once("/admin"),
        OnceResolution::Matched(_)
    ));
    assert!(matches!(
        router.resolve_once("/secret"),
        OnceResolution::Blocked { reason: None, .. }
    ));
    assert!(matches!(
        router.resolve_once("/missing"),
        OnceResolution::NotFound { .. }
    ));
}

#[test]
fn global_guards_run_first_and_only_on_a_match() {
    let calls = Rc::new(RefCell::new(Vec::new()));
    let mut router = Router::new();
    let log = Rc::clone(&calls);
    router.before_each(move |ctx| {
        log.borrow_mut().push(format!("global {}", ctx.path()));
        GuardDecision::allow()
    });
    let log = Rc::clone(&calls);
    router.route("/a", "a").unwrap().guard(move |_| {
        log.borrow_mut().push("route".into());
        GuardDecision::allow()
    });

    assert!(router.resolve("/a").is_matched());
    assert_eq!(*calls.borrow(), ["global /a", "route"]);
    // No match: guards do not run.
    assert!(matches!(
        router.resolve("/missing"),
        Resolution::NotFound { .. }
    ));
    assert_eq!(calls.borrow().len(), 2);
}

#[test]
fn resolve_follows_redirect_chains() {
    let mut router = Router::new();
    router
        .route("/old", "old")
        .unwrap()
        .guard(|_| GuardDecision::redirect("/newer"));
    router
        .route("/newer", "newer")
        .unwrap()
        .guard(|_| GuardDecision::redirect("/newest?from=old"));
    router.route("/newest", "newest").unwrap();

    let resolution = router.resolve("/old");
    let matched = resolution.matched().unwrap();
    assert_eq!(matched.value, &"newest");
    assert_eq!(matched.query().get("from"), Some("old"));
    assert_eq!(resolution.redirects(), ["/newer", "/newest?from=old"]);

    // A redirect to nowhere is NotFound with the chain attached.
    let mut router = Router::new();
    router
        .route("/gone", "gone")
        .unwrap()
        .guard(|_| GuardDecision::redirect("/nowhere"));
    match router.resolve("/gone") {
        Resolution::NotFound {
            location,
            redirects,
        } => {
            assert_eq!(location.path, "/nowhere");
            assert_eq!(redirects, ["/nowhere"]);
        }
        other => panic!("expected not found, got {other:?}"),
    }
}

#[test]
fn redirect_loops_and_limit_are_reported() {
    let mut router = Router::new();
    router
        .route("/a", "a")
        .unwrap()
        .guard(|_| GuardDecision::redirect("/b"));
    router
        .route("/b", "b")
        .unwrap()
        .guard(|_| GuardDecision::redirect("/a"));
    match router.resolve("/a") {
        Resolution::RedirectLoop { chain } => {
            assert_eq!(chain, ["/a", "/b", "/a"]);
        }
        other => panic!("expected loop, got {other:?}"),
    }

    // A long acyclic chain still stops at the limit.
    let mut router = Router::new();
    for i in 0..20 {
        let target = format!("/r{}", i + 1);
        router
            .route(&format!("/r{i}"), i)
            .unwrap()
            .guard(move |_| GuardDecision::redirect(target.clone()));
    }
    router.route("/r20", 20).unwrap();
    router.set_max_redirects(3);
    match router.resolve("/r0") {
        Resolution::RedirectLoop { chain } => {
            assert_eq!(chain, ["/r0", "/r1", "/r2", "/r3", "/r4"]);
        }
        other => panic!("expected limit, got {other:?}"),
    }
    router.set_max_redirects(25);
    assert_eq!(router.resolve("/r0").matched().unwrap().value, &20);

    // Zero limit: any redirect is a loop.
    router.set_max_redirects(0);
    assert!(matches!(
        router.resolve("/r0"),
        Resolution::RedirectLoop { .. }
    ));
}

#[test]
fn relative_redirect_targets_resolve_against_parent() {
    let mut router = Router::new();
    router
        .route("/admin/panel", "panel")
        .unwrap()
        .guard(|_| GuardDecision::redirect("login"));
    router.route("/admin/login", "login").unwrap();
    router
        .route("/search", "search")
        .unwrap()
        .guard(|_| GuardDecision::redirect("?q=rust"));
    match router.resolve_once("/admin/panel") {
        OnceResolution::Redirect { to, .. } => assert_eq!(to, "/admin/login"),
        other => panic!("expected redirect, got {other:?}"),
    }
    match router.resolve_once("/search") {
        OnceResolution::Redirect { to, .. } => assert_eq!(to, "/search?q=rust"),
        other => panic!("expected redirect, got {other:?}"),
    }
}

// ---------- memory history ----------

#[test]
fn memory_history_push_replace_back_forward() {
    let history = MemoryHistory::with_initial("/");
    assert_eq!(history.current_path(), "/");
    assert!(!history.can_go_back());
    assert!(!history.back());

    history.push("/users");
    history.push("/users/42?tab=posts");
    assert_eq!(history.len(), 3);
    assert_eq!(history.index(), 2);
    assert_eq!(history.current().query.get("tab"), Some("posts"));

    assert!(history.back());
    assert_eq!(history.current_path(), "/users");
    assert!(history.can_go_forward());
    // Pushing from the middle discards forward entries.
    history.push("/admin");
    assert_eq!(history.len(), 3);
    assert!(!history.can_go_forward());
    assert_eq!(
        history
            .entries()
            .iter()
            .map(|entry| entry.path.as_str())
            .collect::<Vec<_>>(),
        ["/", "/users", "/admin"]
    );

    history.replace("/login");
    assert_eq!(history.current_path(), "/login");
    assert_eq!(history.len(), 3);

    assert!(history.go(-2));
    assert_eq!(history.current_path(), "/");
    assert!(!history.go(-1)); // out of range: no move
    assert!(!history.go(5)); // all-or-nothing
    assert_eq!(history.current_path(), "/");
    assert!(history.forward());
    assert_eq!(history.current_path(), "/users");
}

#[test]
fn memory_history_listeners_and_unsubscribe() {
    let history = MemoryHistory::new();
    let events = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&events);
    let subscription = history.listen(move |event| {
        log.borrow_mut()
            .push((event.action, event.location.path.clone()));
    });
    assert_eq!(history.listener_count(), 1);

    history.push("/a");
    history.replace("/b");
    history.back();
    history.back(); // no move, no event
    assert_eq!(
        *events.borrow(),
        [
            (HistoryAction::Push, "/a".to_owned()),
            (HistoryAction::Replace, "/b".to_owned()),
            (HistoryAction::Pop, "/".to_owned()),
        ]
    );

    subscription.unsubscribe();
    assert_eq!(history.listener_count(), 0);
    history.push("/c");
    assert_eq!(events.borrow().len(), 3);

    // Dropping the handle unregisters too.
    {
        let _subscription = history.listen(|_| panic!("must not fire"));
        assert_eq!(history.listener_count(), 1);
    }
    assert_eq!(history.listener_count(), 0);
    history.push("/d");
}

#[test]
fn memory_history_clones_share_the_stack() {
    let history = MemoryHistory::with_initial("/start");
    let clone = history.clone();
    clone.push("/next");
    assert_eq!(history.current_path(), "/next");

    let restored = MemoryHistory::from_entries(["/a", "/b", "/c"], 1).unwrap();
    assert_eq!(restored.current_path(), "/b");
    assert!(MemoryHistory::from_entries(Vec::<&str>::new(), 0).is_none());
    assert!(MemoryHistory::from_entries(["/a"], 1).is_none());
}

// ---------- active links ----------

#[test]
fn active_link_exact_and_prefix() {
    assert!(is_active("/users", "/users", ActiveMatch::Exact));
    assert!(is_active("/users/", "/users", ActiveMatch::Exact));
    assert!(!is_active("/users/42", "/users", ActiveMatch::Exact));
    assert!(is_active("/users/42", "/users", ActiveMatch::Prefix));
    assert!(is_active("/users", "/users", ActiveMatch::Prefix));
    assert!(!is_active("/users2", "/users", ActiveMatch::Prefix));
    assert!(!is_active("/users", "/users/42", ActiveMatch::Prefix));
    // Root as a prefix would always be active, so it is exact-only.
    assert!(is_active("/", "/", ActiveMatch::Prefix));
    assert!(!is_active("/users", "/", ActiveMatch::Prefix));
    // Query and fragment are ignored; segments compare decoded.
    assert!(is_active("/users?tab=x#top", "/users", ActiveMatch::Exact));
    assert!(is_active("/a%20b/c", "/a b", ActiveMatch::Prefix));

    assert!(is_pattern_active("/users/42", "/users/:id"));
    assert!(!is_pattern_active("/users", "/users/:id"));
    assert!(!is_pattern_active("/users/42", "/a//b"));
}

#[test]
fn a_url_inside_the_query_is_not_treated_as_the_origin() {
    let location = rediv_router::Location::parse("/login?next=https://example.com/home");
    assert_eq!(location.path, "/login");
    assert_eq!(location.query.get("next"), Some("https://example.com/home"));

    let absolute = rediv_router::Location::parse("https://example.com/users/42");
    assert_eq!(absolute.path, "/users/42");
}
