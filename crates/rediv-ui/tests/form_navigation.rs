//! Form controls, field wiring, breadcrumb, tabs, accordion,
//! pagination and tooltip placement.

use rediv_ui::{
    Accordion, AccordionItem, AccordionState, Breadcrumb, BreadcrumbItem, Checkbox, Field, Input,
    InputType, PageItem, Pagination, Placement, Rect, Resize, Select, SelectOption, Size2, Switch,
    Tabs, TabsState, Textarea, Tooltip, pagination_range, place_tooltip,
};

#[test]
fn input_renders_type_value_and_state() {
    let html = Input::new()
        .id("email")
        .name("email")
        .input_type(InputType::Email)
        .value("ada@example.com")
        .placeholder("you@example.com")
        .required(true)
        .autocomplete("email")
        .to_html();
    assert!(
        html.starts_with("<input class=\"input input-md\" type=\"email\""),
        "{html}"
    );
    assert!(html.contains("name=\"email\" id=\"email\""));
    assert!(html.contains("value=\"ada@example.com\""));
    assert!(html.contains("placeholder=\"you@example.com\""));
    assert!(html.contains("required"));
    assert!(html.contains("autocomplete=\"email\""));
    assert!(!html.contains("aria-invalid"));
}

#[test]
fn invalid_input_gets_class_aria_and_described_by() {
    let html = Input::new()
        .invalid(true)
        .described_by("email-hint")
        .described_by("email-error")
        .to_html();
    assert!(
        html.contains("class=\"input input-md is-invalid\""),
        "{html}"
    );
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("aria-describedby=\"email-hint email-error\""));
}

#[test]
fn textarea_value_is_escaped_text_content() {
    let html = Textarea::new()
        .rows(6)
        .maxlength(280)
        .resize(Resize::None)
        .value("a < b & c")
        .to_html();
    assert!(
        html.contains("class=\"textarea textarea-md resize-none\""),
        "{html}"
    );
    assert!(html.contains("rows=\"6\""));
    assert!(html.contains("maxlength=\"280\""));
    assert!(html.contains(">a &lt; b &amp; c</textarea>"));
}

#[test]
fn select_placeholder_and_selected_option() {
    let html = Select::new()
        .placeholder("Choose a country")
        .option(SelectOption::new("cz", "Czechia"))
        .option(SelectOption::new("sk", "Slovakia").disabled(true))
        .to_html();
    assert!(
        html.contains("<option value=\"\" disabled selected>Choose a country</option>"),
        "{html}"
    );
    assert!(html.contains("<option value=\"sk\" disabled>Slovakia</option>"));

    let chosen = Select::new()
        .placeholder("Choose")
        .options([
            SelectOption::new("cz", "Czechia"),
            SelectOption::new("sk", "Slovakia"),
        ])
        .selected("sk")
        .to_html();
    assert!(
        chosen.contains("<option value=\"\" disabled>Choose</option>"),
        "{chosen}"
    );
    assert!(chosen.contains("<option value=\"sk\" selected>Slovakia</option>"));
}

#[test]
fn checkbox_label_checked_and_indeterminate() {
    let html = Checkbox::new()
        .label("Accept terms")
        .name("terms")
        .checked(true)
        .required(true)
        .to_html();
    assert!(html.starts_with("<label class=\"checkbox\">"), "{html}");
    assert!(html.contains("type=\"checkbox\" name=\"terms\" checked required"));
    assert!(html.contains("<span class=\"checkbox-label\">Accept terms</span>"));

    let mixed = Checkbox::new().indeterminate(true).to_html();
    assert!(mixed.contains("aria-checked=\"mixed\""), "{mixed}");
    assert!(mixed.contains("data-indeterminate=\"true\""));
    assert!(!mixed.contains("<label"));
}

#[test]
fn switch_renders_role_and_state() {
    let on = Switch::new().label("Notifications").checked(true).to_html();
    assert!(on.contains("class=\"switch is-on\""), "{on}");
    assert!(on.contains("role=\"switch\" aria-checked=\"true\""));
    assert!(on.contains("<span class=\"switch-label\">Notifications</span>"));

    let off = Switch::new().disabled(true).to_html();
    assert!(off.contains("class=\"switch is-off\""));
    assert!(off.contains("aria-checked=\"false\" disabled"));
}

#[test]
fn field_wires_hint_and_error_to_control() {
    let field = Field::new(
        "email",
        "Email",
        Input::new().id("email").described_by("custom-note").spec(),
    )
    .hint("We never share it")
    .error("Required")
    .required(true);
    let html = field.to_html();
    assert!(
        html.contains("<label class=\"field-label\" for=\"email\">Email"),
        "{html}"
    );
    assert!(html.contains("field-required"));
    // Existing described-by is kept, hint and error ids appended.
    assert!(
        html.contains("aria-describedby=\"custom-note email-hint email-error\""),
        "{html}"
    );
    assert!(html.contains("aria-invalid=\"true\""));
    assert!(html.contains("<p class=\"field-hint\" id=\"email-hint\">We never share it</p>"));
    assert!(
        html.contains("<p class=\"field-error\" id=\"email-error\" role=\"alert\">Required</p>")
    );
    assert_eq!(field.hint_id(), "email-hint");
    assert_eq!(field.error_id(), "email-error");
}

#[test]
fn field_without_error_does_not_mark_invalid() {
    let html = Field::new("name", "Name", Input::new().id("name").spec())
        .hint("Your display name")
        .to_html();
    assert!(html.contains("aria-describedby=\"name-hint\""), "{html}");
    assert!(!html.contains("aria-invalid"));
    assert!(!html.contains("field-error"));
}

#[test]
fn breadcrumb_marks_last_item_current() {
    let html = Breadcrumb::new([
        BreadcrumbItem::link("Home", "/"),
        BreadcrumbItem::link("Settings", "/settings"),
        BreadcrumbItem::new("Profile"),
    ])
    .to_html();
    assert!(
        html.starts_with("<nav aria-label=\"Breadcrumb\">"),
        "{html}"
    );
    assert!(html.contains("<a class=\"breadcrumb-link\" href=\"/\">Home</a>"));
    assert!(html.contains("breadcrumb-item is-current"));
    assert!(html.contains("<span aria-current=\"page\">Profile</span>"));
    assert_eq!(html.matches("breadcrumb-separator").count(), 2);
}

#[test]
fn tabs_state_keyboard_wraps_and_skips_disabled() {
    let mut state = TabsState::with_disabled(4, [1]);
    assert_eq!(state.selected(), Some(0));
    assert!(state.handle_key("ArrowRight")); // skips disabled 1
    assert_eq!(state.selected(), Some(2));
    assert!(state.handle_key("ArrowRight"));
    assert_eq!(state.selected(), Some(3));
    assert!(state.handle_key("ArrowRight")); // wraps
    assert_eq!(state.selected(), Some(0));
    assert!(state.handle_key("ArrowLeft")); // wraps back
    assert_eq!(state.selected(), Some(3));
    assert!(state.handle_key("Home"));
    assert_eq!(state.selected(), Some(0));
    assert!(state.handle_key("End"));
    assert_eq!(state.selected(), Some(3));
    assert!(!state.handle_key("Tab"));
    assert!(!state.select(1)); // disabled
    assert!(!state.select(99)); // out of range
    assert_eq!(state.tabindex(3), 0);
    assert_eq!(state.tabindex(0), -1);
}

#[test]
fn tabs_state_empty_and_all_disabled() {
    let mut empty = TabsState::new(0);
    assert_eq!(empty.selected(), None);
    assert_eq!(empty.next(), None);
    assert!(empty.handle_key("ArrowRight")); // handled, just nowhere to go

    let all_disabled = TabsState::with_disabled(2, [0, 1]);
    assert_eq!(all_disabled.selected(), None);
}

#[test]
fn tabs_render_tablist_with_roving_tabindex() {
    let tabs = Tabs::new(["Overview", "Activity", "Settings"])
        .selected(1)
        .disabled([2])
        .base_id("profile");
    let html = tabs.to_html();
    assert!(html.contains("role=\"tablist\""), "{html}");
    assert!(
        html.contains("id=\"profile-tab-1\" aria-selected=\"true\""),
        "{html}"
    );
    assert!(html.contains("aria-controls=\"profile-panel-1\" tabindex=\"0\" data-index=\"1\""));
    assert!(html.contains("tabindex=\"-1\" data-index=\"0\""));
    assert!(html.contains("data-index=\"2\" disabled"));

    let panel = tabs.panel_spec(1, "Activity feed").to_html();
    assert!(
        panel.contains("role=\"tabpanel\" id=\"profile-panel-1\""),
        "{panel}"
    );
    assert!(!panel.contains("hidden"));
    assert!(tabs.panel_spec(0, "Overview").to_html().contains("hidden"));
}

#[test]
fn accordion_state_single_and_multiple_modes() {
    let mut single = AccordionState::new(3, false);
    assert!(single.open(0));
    assert!(single.open(2));
    assert_eq!(single.open_indices(), vec![2]); // opening closed the other
    assert!(!single.toggle(2)); // toggling open section closes it
    assert!(single.open_indices().is_empty());
    assert!(!single.open(99));

    let mut multiple = AccordionState::new(3, true);
    multiple.open(0);
    multiple.open(2);
    assert_eq!(multiple.open_indices(), vec![0, 2]);
    multiple.close_all();
    assert!(multiple.open_indices().is_empty());
}

#[test]
fn accordion_renders_expanded_and_hidden() {
    let html = Accordion::new([
        AccordionItem::new("Shipping", "Ships in 2 days."),
        AccordionItem::new("Returns", "30 days, no questions."),
    ])
    .open(1)
    .to_html();
    assert!(html.contains("accordion-item is-open"), "{html}");
    assert!(html.contains("aria-expanded=\"true\" aria-controls=\"accordion-panel-1\""));
    assert!(html.contains("aria-expanded=\"false\" aria-controls=\"accordion-panel-0\""));
    assert!(
        html.contains("id=\"accordion-panel-0\" aria-labelledby=\"accordion-trigger-0\" hidden")
    );
    assert!(html.contains("<p>30 days, no questions.</p>"));
}

#[test]
fn pagination_range_middle_edges_and_small_totals() {
    use PageItem::{Ellipsis, Page};
    assert_eq!(pagination_range(1, 0, 1), vec![]);
    assert_eq!(pagination_range(1, 1, 1), vec![Page(1)]);
    assert_eq!(
        pagination_range(3, 5, 1),
        vec![Page(1), Page(2), Page(3), Page(4), Page(5)]
    );
    assert_eq!(
        pagination_range(1, 10, 1),
        vec![
            Page(1),
            Page(2),
            Page(3),
            Page(4),
            Page(5),
            Ellipsis,
            Page(10)
        ]
    );
    assert_eq!(
        pagination_range(10, 10, 1),
        vec![
            Page(1),
            Ellipsis,
            Page(6),
            Page(7),
            Page(8),
            Page(9),
            Page(10)
        ]
    );
    assert_eq!(
        pagination_range(5, 10, 1),
        vec![
            Page(1),
            Ellipsis,
            Page(4),
            Page(5),
            Page(6),
            Ellipsis,
            Page(10)
        ]
    );
    // A one-page gap shows the page, not an ellipsis.
    assert_eq!(
        pagination_range(4, 7, 1),
        vec![
            Page(1),
            Page(2),
            Page(3),
            Page(4),
            Page(5),
            Page(6),
            Page(7)
        ]
    );
    // Current clamps into range.
    assert_eq!(pagination_range(99, 10, 1), pagination_range(10, 10, 1));
    // Wider sibling window.
    assert_eq!(
        pagination_range(10, 20, 2),
        vec![
            Page(1),
            Ellipsis,
            Page(8),
            Page(9),
            Page(10),
            Page(11),
            Page(12),
            Ellipsis,
            Page(20)
        ]
    );
}

#[test]
fn pagination_renders_buttons_prev_next_and_current() {
    let html = Pagination::new(1, 10).to_html();
    assert!(html.contains("aria-label=\"Pagination\""), "{html}");
    assert!(html.contains("aria-label=\"Previous page\""), "{html}");
    assert!(html.contains("is-disabled"), "{html}"); // prev disabled on page 1
    assert!(html.contains("class=\"page-link is-active\""), "{html}");
    assert!(html.contains("data-page=\"1\" aria-current=\"page\">1</button>"));
    assert!(html.contains("page-ellipsis"));

    let last = Pagination::new(10, 10).to_html();
    assert!(last.contains("data-page=\"10\" aria-current=\"page\">10</button>"));
    assert!(Pagination::new(1, 10).has_next());
    assert!(!Pagination::new(1, 10).has_prev());
}

#[test]
fn pagination_href_mode_renders_links() {
    let html = Pagination::new(2, 3)
        .href_pattern("/items?page={page}")
        .to_html();
    assert!(
        html.contains("<a class=\"page-link\" href=\"/items?page=1\" data-page=\"1\">1</a>"),
        "{html}"
    );
    assert!(
        html.contains("href=\"/items?page=3\" data-page=\"3\""),
        "{html}"
    );
    // Disabled prev in href mode is an inert link with aria-disabled.
    let first = Pagination::new(1, 3)
        .href_pattern("/items?page={page}")
        .to_html();
    assert!(first.contains("aria-disabled=\"true\""), "{first}");
}

#[test]
fn tooltip_flips_when_preferred_side_does_not_fit() {
    let viewport = Rect::new(0.0, 0.0, 800.0, 600.0);
    let size = Size2 {
        width: 120.0,
        height: 32.0,
    };
    // Anchor near the top: Top does not fit, flips to Bottom.
    let anchor = Rect::new(340.0, 10.0, 120.0, 40.0);
    let placed = place_tooltip(anchor, size, viewport, Placement::Top, 8.0);
    assert_eq!(placed.placement, Placement::Bottom);
    assert_eq!(placed.y, 58.0);
    assert_eq!(placed.x, 340.0); // centered on the anchor

    // Anchor with room above keeps Top.
    let anchor = Rect::new(340.0, 300.0, 120.0, 40.0);
    let placed = place_tooltip(anchor, size, viewport, Placement::Top, 8.0);
    assert_eq!(placed.placement, Placement::Top);
    assert_eq!(placed.y, 260.0);
}

#[test]
fn tooltip_clamps_into_viewport() {
    let viewport = Rect::new(0.0, 0.0, 800.0, 600.0);
    let size = Size2 {
        width: 200.0,
        height: 32.0,
    };
    // Anchor at the right edge: centered tooltip would overflow.
    let anchor = Rect::new(760.0, 300.0, 40.0, 40.0);
    let placed = place_tooltip(anchor, size, viewport, Placement::Bottom, 8.0);
    assert_eq!(placed.x, 600.0); // 800 - 200

    // Left placement with no room flips to Right.
    let anchor = Rect::new(10.0, 300.0, 40.0, 40.0);
    let placed = place_tooltip(anchor, size, viewport, Placement::Left, 8.0);
    assert_eq!(placed.placement, Placement::Right);
    assert_eq!(placed.x, 58.0);
    assert_eq!(Placement::Left.opposite(), Placement::Right);
}

#[test]
fn tooltip_spec_and_wrap() {
    let tooltip = Tooltip::new("Saves your work")
        .placement(Placement::Bottom)
        .id("save-tip");
    assert_eq!(
        tooltip.to_html(),
        "<span class=\"tooltip tooltip-bottom\" role=\"tooltip\" id=\"save-tip\">Saves your work</span>"
    );
    let wrapped = tooltip.wrap(rediv_ui::Button::new("Save").spec()).to_html();
    assert!(
        wrapped.starts_with("<span class=\"tooltip-wrap\"><button"),
        "{wrapped}"
    );
    assert!(wrapped.contains("role=\"tooltip\""));
}

#[test]
fn pagination_range_handles_the_largest_page_numbers() {
    let pages = rediv_ui::pagination_range(u32::MAX, u32::MAX, 2);
    assert_eq!(pages.last(), Some(&rediv_ui::PageItem::Page(u32::MAX)));
}
