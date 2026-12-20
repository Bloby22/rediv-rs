//! A small native tour of the router core: matching, guards,
//! redirects, URL building, memory history and active links.
//!
//! Run with `cargo run -p rediv-router --example router`.

use std::cell::Cell;
use std::rc::Rc;

use rediv_router::{
    ActiveMatch, GuardDecision, MemoryHistory, Query, Resolution, RouteGroup, Router, build_url,
    is_active,
};

#[derive(Debug, PartialEq)]
enum Page {
    Home,
    UserList,
    User,
    NewUser,
    OrgMember,
    Files,
    Admin,
    Login,
    NotFound,
}

fn main() {
    let logged_in = Rc::new(Cell::new(false));

    let mut router = Router::new();
    router.route("/", Page::Home).unwrap();
    router.route("/users", Page::UserList).unwrap();
    // Registered before the static route on purpose: specificity, not
    // registration order, decides that /users/new is not an id.
    router.route("/users/:id", Page::User).unwrap();
    router.route("/users/new", Page::NewUser).unwrap();
    router.route("/files/*rest", Page::Files).unwrap();
    router.route("/login", Page::Login).unwrap();
    let guard_flag = Rc::clone(&logged_in);
    router
        .route("/admin", Page::Admin)
        .unwrap()
        .guard(move |_| {
            if guard_flag.get() {
                GuardDecision::allow()
            } else {
                GuardDecision::redirect("/login?next=/admin")
            }
        });

    // Nested routes: prefix parameters are captured with the child's.
    let mut orgs = RouteGroup::new("/orgs/:org").unwrap();
    orgs.route("/members/:id", Page::OrgMember).unwrap();
    router.mount(orgs);

    router.route("/*rest", Page::NotFound).unwrap();

    for path in [
        "/",
        "/users/new",
        "/users/42?tab=posts&tag=rust&tag=wasm#top",
        "/orgs/acme/members/7",
        "/files/docs/2026/report%20final.pdf",
        "/admin",
        "/no/such/page",
    ] {
        match router.resolve(path) {
            Resolution::Matched { matched, redirects } => {
                println!(
                    "{path}\n  -> {:?} pattern={} params={:?} query={:?} fragment={:?} redirects={redirects:?}",
                    matched.value,
                    matched.pattern,
                    matched.params.iter().collect::<Vec<_>>(),
                    matched.query().iter().collect::<Vec<_>>(),
                    matched.fragment(),
                );
            }
            other => println!("{path}\n  -> {other:?}"),
        }
    }

    logged_in.set(true);
    println!(
        "\nafter login, /admin -> {:?}",
        router.resolve("/admin").matched().map(|m| m.value)
    );

    // URL building percent-encodes values.
    let mut query = Query::new();
    query.push("tab", "my posts");
    let url = build_url("/users/:id", [("id", "a/b c")], &query, Some("top")).unwrap();
    println!("\nbuilt URL: {url}");

    // Memory history with a listener.
    let history = MemoryHistory::with_initial("/");
    let _subscription = history.listen(|event| {
        println!("history {:?}: {}", event.action, event.location);
    });
    history.push("/users");
    history.push("/users/42");
    history.back();
    history.push("/admin"); // discards the forward entry
    history.replace("/login");
    println!(
        "history now at {} ({} entries, index {})",
        history.current(),
        history.len(),
        history.index()
    );

    // Active links.
    for (current, target) in [
        ("/users/42", "/users"),
        ("/users2", "/users"),
        ("/anything", "/"),
        ("/", "/"),
    ] {
        println!(
            "link {target} active at {current}: prefix={} exact={}",
            is_active(current, target, ActiveMatch::Prefix),
            is_active(current, target, ActiveMatch::Exact),
        );
    }
}
