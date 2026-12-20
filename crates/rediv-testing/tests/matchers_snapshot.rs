use rediv_testing::{
    assert_snapshot, check_snapshot, contains, el, expect, line_diff, pretty, render_tree,
};

#[test]
fn matchers_pass_and_negate() {
    let screen = render_tree(
        el("button")
            .class("primary large")
            .attr("data-variant", "solid")
            .child("Save changes")
            .build(),
    );
    let button = screen.get_by_role("button");
    expect(&button).to_have_text_content(contains("Save"));
    expect(&button).to_have_class("primary");
    expect(&button).to_have_attribute("data-variant", Some("solid"));
    expect(&button).not().to_have_attribute("disabled", None);
    expect(&button).to_be_enabled();
    expect(&button).to_be_visible();
    expect(&button).to_have_role("button");
    expect(&button).to_have_accessible_name("Save changes");
    expect(&button).not().to_be_disabled();
    expect(&button).not().to_have_class("danger");
}

#[test]
fn matcher_failures_are_readable() {
    let screen = render_tree(el("button").class("primary").child("Save").build());
    let button = screen.get_by_role("button");
    let error = expect(&button).check_to_have_class("danger").unwrap_err();
    assert!(error.contains("danger"), "{error}");
    assert!(error.contains("primary"), "{error}");
    assert!(error.contains("<button"), "{error}");

    let error = expect(&button)
        .check_to_have_text_content("Delete")
        .unwrap_err();
    assert!(error.contains("Save"), "{error}");

    let error = expect(&button).not().check_to_be_enabled().unwrap_err();
    assert!(error.contains("NOT"), "{error}");
}

#[test]
fn visibility_and_disabled_matchers() {
    let screen = render_tree(
        el("div")
            .child(
                el("input")
                    .attr("type", "hidden")
                    .aria_label("secret")
                    .build(),
            )
            .child(
                el("div")
                    .style("visibility", "hidden")
                    .child(el("span").child("Ghost").build())
                    .build(),
            )
            .child(
                el("button")
                    .attr("aria-disabled", "true")
                    .child("Aria off")
                    .build(),
            )
            .build(),
    );
    expect(&screen.get_by_label_text("secret"))
        .not()
        .to_be_visible();
    expect(&screen.get_by_text("Ghost")).not().to_be_visible();
    expect(&screen.get_by_role_named("button", "Aria off")).to_be_disabled();
}

#[test]
fn empty_and_child_count_matchers() {
    let screen = render_tree(
        el("ul")
            .child(el("li").child("one").build())
            .child(el("li").child("two").build())
            .build(),
    );
    let list = screen.get_by_role("list");
    expect(&list).to_have_child_count(2);
    expect(&list).not().to_be_empty();
    let empty = render_tree(el("div").test_id("box").build());
    expect(&empty.get_by_test_id("box")).to_be_empty();
}

#[test]
fn pretty_is_deterministic_regardless_of_builder_order() {
    let a = el("button")
        .attr("id", "save")
        .class("primary")
        .attr("type", "submit")
        .handler_id("click", "save")
        .child("Save")
        .build();
    let b = el("button")
        .handler_id("click", "save")
        .attr("type", "submit")
        .class("primary")
        .attr("id", "save")
        .child("Save")
        .build();
    assert_eq!(pretty(&a), pretty(&b));
    assert_eq!(
        pretty(&a),
        "<button class=\"primary\" id=\"save\" type=\"submit\" on:click=\"save\">Save</button>"
    );
}

#[test]
fn pretty_handles_void_escaping_and_fragments() {
    let tree = el("div")
        .child(
            el("img")
                .attr("src", "a&b.png")
                .attr("alt", "x \"y\"")
                .build(),
        )
        .child(el("p").child("1 < 2 & 3 > 2").build())
        .child(
            el("input")
                .attr("type", "checkbox")
                .bool_attr("checked", true)
                .build(),
        )
        .build();
    let snapshot = pretty(&tree);
    assert!(
        snapshot.contains("<img alt=\"x &quot;y&quot;\" src=\"a&amp;b.png\" />"),
        "{snapshot}"
    );
    assert!(
        snapshot.contains("<p>1 &lt; 2 &amp; 3 &gt; 2</p>"),
        "{snapshot}"
    );
    assert!(snapshot.contains("checked"), "{snapshot}");
    assert!(!snapshot.contains("checked=\"\""), "{snapshot}");
}

#[test]
fn inline_snapshot_and_diff() {
    let tree = el("ul")
        .child(el("li").child("one").build())
        .child(el("li").child("two").build())
        .build();
    assert_snapshot(&tree, "<ul>\n  <li>one</li>\n  <li>two</li>\n</ul>");
    let error = check_snapshot(&tree, "<ul>\n  <li>one</li>\n  <li>three</li>\n</ul>").unwrap_err();
    assert!(error.contains("-   <li>three</li>"), "{error}");
    assert!(error.contains("+   <li>two</li>"), "{error}");
    assert_eq!(line_diff("a\nb", "a\nb"), "");
}

#[test]
fn file_snapshot_matches_committed_fixture() {
    // tests/snapshots/greeting.snap is committed; update it with
    // REDIV_UPDATE_SNAPSHOTS=1 cargo test -p rediv-testing
    let screen = render_tree(
        el("section")
            .aria_label("Greeting")
            .child(el("h2").child("Hello").build())
            .child(el("p").child("Welcome back.").build())
            .build(),
    );
    screen.assert_snapshot_file("greeting");
}

#[test]
fn screen_snapshot_helpers() {
    let screen = render_tree(el("p").class("lead").child("Hi").build());
    assert_eq!(screen.snapshot(), "<p class=\"lead\">Hi</p>");
    screen.assert_snapshot("<p class=\"lead\">Hi</p>");
    assert!(screen.debug().contains("lead"));
}
