use rediv_testing::{
    RoleQuery, contains, contains_ignore_case, el, exact_ignore_case, fragment, render_tree,
};

fn page() -> rediv_testing::Screen {
    render_tree(
        el("main")
            .child(el("h1").child("Settings").build())
            .child(
                el("form")
                    .child(
                        el("label")
                            .attr("for", "email")
                            .child("Email address")
                            .build(),
                    )
                    .child(
                        el("input")
                            .id("email")
                            .attr("type", "email")
                            .placeholder("you@example.com")
                            .build(),
                    )
                    .child(
                        el("label")
                            .child("Subscribe")
                            .child(el("input").attr("type", "checkbox").build())
                            .build(),
                    )
                    .child(el("button").class("primary").child("Save").build())
                    .child(el("button").child("Cancel").build())
                    .build(),
            )
            .child(el("a").attr("href", "/home").child("Home").build())
            .child(el("img").attr("alt", "Company logo").build())
            .child(el("div").test_id("status").child("Ready").build())
            .build(),
    )
}

#[test]
fn get_by_role_with_accessible_name() {
    let screen = page();
    let save = screen.get_by_role_named("button", "Save");
    assert_eq!(save.tag(), "button");
    assert!(save.has_class("primary"));
    assert_eq!(screen.get_all_by_role(&RoleQuery::new("button")).len(), 2);
    assert_eq!(screen.get_by_role("heading").text_content(), "Settings");
    assert_eq!(screen.get_by_role_named("link", "Home").tag(), "a");
    assert_eq!(screen.get_by_role_named("img", "Company logo").tag(), "img");
    assert_eq!(screen.get_by_role("main").tag(), "main");
}

#[test]
fn get_by_label_text_for_and_wrapping() {
    let screen = page();
    let email = screen.get_by_label_text("Email address");
    assert_eq!(email.attr("type"), Some("email"));
    assert_eq!(email.accessible_name(), Some("Email address"));

    let checkbox = screen.get_by_label_text("Subscribe");
    assert_eq!(checkbox.role(), Some("checkbox"));
    assert_eq!(
        screen.get_by_role_named("checkbox", "Subscribe").tag(),
        "input"
    );
}

#[test]
fn get_by_text_placeholder_test_id_and_friends() {
    let screen = page();
    assert_eq!(screen.get_by_text("Ready").tag(), "div");
    assert_eq!(screen.get_by_text(contains("Sett")).tag(), "h1");
    assert_eq!(
        screen.get_by_text(exact_ignore_case("settings")).tag(),
        "h1"
    );
    assert_eq!(screen.get_by_placeholder("you@example.com").tag(), "input");
    assert_eq!(
        screen
            .get_by_placeholder(contains_ignore_case("EXAMPLE"))
            .attr("id"),
        Some("email")
    );
    assert_eq!(screen.get_by_test_id("status").text_content(), "Ready");
    assert_eq!(screen.get_by_id("email").tag(), "input");
    assert_eq!(screen.get_by_class("primary").text_content(), "Save");
    assert_eq!(screen.get_all_by_tag("button").len(), 2);
    assert_eq!(screen.get_all_by_attr("type", Some("checkbox")).len(), 1);
    assert_eq!(screen.get_all_by_attr("placeholder", None).len(), 1);
}

#[test]
fn text_query_returns_deepest_match() {
    let screen = render_tree(
        el("div")
            .child(el("p").child(el("span").child("Hello").build()).build())
            .build(),
    );
    assert_eq!(screen.get_by_text("Hello").tag(), "span");
    assert_eq!(screen.get_all_by_text("Hello").len(), 1);
}

#[test]
fn query_by_returns_none_when_absent() {
    let screen = page();
    assert!(screen.query_by_text("Nope").is_none());
    assert!(screen.query_by_role("dialog").is_none());
    assert!(screen.query_by_test_id("missing").is_none());
    assert!(screen.query_by_label_text("Password").is_none());
}

#[test]
#[should_panic(expected = "unable to find an element with text exactly \"Nope\"")]
fn get_by_text_panics_with_tree() {
    let screen = page();
    let _ = screen.get_by_text("Nope");
}

#[test]
#[should_panic(expected = "found 2 elements with role \"button\"")]
fn get_by_role_panics_on_multiple() {
    let screen = page();
    let _ = screen.get_by_role("button");
}

#[test]
fn hidden_elements_excluded_from_role_queries_by_default() {
    let screen = render_tree(
        el("div")
            .child(el("button").child("Visible").build())
            .child(
                el("button")
                    .style("display", "none")
                    .child("Hidden")
                    .build(),
            )
            .child(
                el("div")
                    .attr("hidden", "")
                    .child(el("button").child("Nested hidden").build())
                    .build(),
            )
            .build(),
    );
    assert_eq!(screen.get_all_by_role(&RoleQuery::new("button")).len(), 1);
    assert_eq!(
        screen
            .get_all_by_role(&RoleQuery::new("button").include_hidden(true))
            .len(),
        3
    );
    // Text queries still see hidden content, like Testing Library.
    assert_eq!(screen.get_by_text("Nested hidden").tag(), "button");
    assert!(!screen.get_by_text("Nested hidden").is_visible());
    assert!(screen.get_by_text("Visible").is_visible());
}

#[test]
fn explicit_role_overrides_and_none_removes() {
    let screen = render_tree(
        el("div")
            .child(
                el("div")
                    .role("button")
                    .aria_label("Custom")
                    .child("x")
                    .build(),
            )
            .child(el("button").role("none").child("Not a button").build())
            .child(el("img").attr("alt", "").build())
            .child(el("a").child("No href").build())
            .build(),
    );
    assert_eq!(screen.get_by_role_named("button", "Custom").tag(), "div");
    assert_eq!(screen.get_all_by_role(&RoleQuery::new("button")).len(), 1);
    assert!(screen.query_by_role("img").is_none());
    assert!(screen.query_by_role("link").is_none());
}

#[test]
fn accessible_name_precedence() {
    let screen = render_tree(
        el("div")
            .child(el("span").id("lbl").child("From labelledby").build())
            .child(
                el("button")
                    .attr("aria-labelledby", "lbl")
                    .child("Ignored text")
                    .build(),
            )
            .child(
                el("button")
                    .aria_label("From aria-label")
                    .child("Ignored too")
                    .build(),
            )
            .child(el("input").attr("type", "submit").value("Send now").build())
            .child(el("input").placeholder("Search the docs").build())
            .build(),
    );
    assert_eq!(
        screen.get_by_role_named("button", "From labelledby").tag(),
        "button"
    );
    assert_eq!(
        screen.get_by_role_named("button", "From aria-label").tag(),
        "button"
    );
    assert_eq!(
        screen.get_by_role_named("button", "Send now").tag(),
        "input"
    );
    assert_eq!(
        screen.get_by_role_named("textbox", "Search the docs").tag(),
        "input"
    );
}

#[test]
fn fragment_root_and_whitespace_normalization() {
    let screen = render_tree(fragment([
        el("p").child("  Hello\n   world ").build(),
        el("p").child("Second").build(),
    ]));
    assert_eq!(screen.get_by_text("Hello world").tag(), "p");
    assert_eq!(screen.get_all_by_tag("p").len(), 2);
}

#[test]
fn input_type_roles() {
    let screen = render_tree(
        el("div")
            .child(el("input").attr("type", "search").aria_label("q").build())
            .child(el("input").attr("type", "number").aria_label("n").build())
            .child(el("input").attr("type", "range").aria_label("r").build())
            .child(el("input").attr("type", "radio").aria_label("pick").build())
            .child(el("select").aria_label("choice").build())
            .child(el("textarea").aria_label("bio").build())
            .build(),
    );
    assert_eq!(screen.get_by_role_named("searchbox", "q").tag(), "input");
    assert_eq!(screen.get_by_role_named("spinbutton", "n").tag(), "input");
    assert_eq!(screen.get_by_role_named("slider", "r").tag(), "input");
    assert_eq!(screen.get_by_role_named("radio", "pick").tag(), "input");
    assert_eq!(
        screen.get_by_role_named("combobox", "choice").tag(),
        "select"
    );
    assert_eq!(screen.get_by_role_named("textbox", "bio").tag(), "textarea");
}
