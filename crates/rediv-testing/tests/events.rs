use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rediv_testing::{Event, EventError, el, expect, render, render_tree};

#[test]
fn click_rerenders_and_handle_survives() {
    let count = Rc::new(Cell::new(0));
    let in_component = count.clone();
    let mut screen = render(move || {
        let count = in_component.clone();
        el("button")
            .child(format!("Count: {}", count.get()))
            .on_click(move |_| count.set(count.get() + 1))
            .build()
    });
    let button = screen.get_by_role("button");
    screen.click(&button);
    screen.click(&button);
    assert_eq!(count.get(), 2);
    assert_eq!(screen.render_count(), 3);
    expect(&screen.get_by_role("button")).to_have_text_content("Count: 2");
    screen.assert_in_document(&button);
}

#[test]
fn disabled_click_is_rejected() {
    let mut screen = render_tree(
        el("div")
            .child(el("button").disabled(true).child("Off").build())
            .child(
                el("fieldset")
                    .attr("disabled", "")
                    .child(el("button").child("In fieldset").build())
                    .build(),
            )
            .build(),
    );
    let off = screen.get_by_role_named("button", "Off");
    assert_eq!(
        screen.try_click(&off),
        Err(EventError::Disabled {
            tag: "button".to_string()
        })
    );
    let nested = screen.get_by_role_named("button", "In fieldset");
    assert!(matches!(
        screen.try_click(&nested),
        Err(EventError::Disabled { .. })
    ));
}

#[test]
#[should_panic(expected = "cannot interact with disabled <button>")]
fn disabled_click_panics() {
    let mut screen = render_tree(el("button").disabled(true).child("Off").build());
    let button = screen.get_by_role("button");
    screen.click(&button);
}

#[test]
fn checkbox_toggles_and_fires_change() {
    let seen = Rc::new(RefCell::new(Vec::new()));
    let in_handler = seen.clone();
    let mut screen = render_tree(
        el("label")
            .child("Agree")
            .child(
                el("input")
                    .attr("type", "checkbox")
                    .on("change", move |event| {
                        in_handler.borrow_mut().push(event.checked);
                    })
                    .build(),
            )
            .build(),
    );
    let checkbox = screen.get_by_role("checkbox");
    screen.click(&checkbox);
    expect(&screen.get_by_role("checkbox")).to_be_checked();
    screen.click(&checkbox);
    expect(&screen.get_by_role("checkbox"))
        .not()
        .to_be_checked();
    assert_eq!(*seen.borrow(), vec![Some(true), Some(false)]);
}

#[test]
fn label_click_forwards_to_control() {
    let mut screen = render_tree(
        el("div")
            .child(el("label").attr("for", "agree").child("Agree").build())
            .child(el("input").id("agree").attr("type", "checkbox").build())
            .build(),
    );
    let label = screen.get_by_text("Agree");
    screen.click(&label);
    expect(&screen.get_by_role("checkbox")).to_be_checked();
}

#[test]
fn radio_group_unchecks_siblings() {
    let mut screen = render_tree(
        el("div")
            .child(
                el("input")
                    .attr("type", "radio")
                    .attr("name", "size")
                    .aria_label("small")
                    .bool_attr("checked", true)
                    .build(),
            )
            .child(
                el("input")
                    .attr("type", "radio")
                    .attr("name", "size")
                    .aria_label("large")
                    .build(),
            )
            .build(),
    );
    let large = screen.get_by_role_named("radio", "large");
    screen.click(&large);
    expect(&screen.get_by_role_named("radio", "large")).to_be_checked();
    expect(&screen.get_by_role_named("radio", "small"))
        .not()
        .to_be_checked();
}

#[test]
fn type_text_fires_per_character_events_into_controlled_input() {
    let value = Rc::new(RefCell::new(String::new()));
    let kinds = Rc::new(RefCell::new(Vec::new()));
    let in_component = value.clone();
    let kinds_in = kinds.clone();
    let mut screen = render(move || {
        let value = in_component.clone();
        let setter = value.clone();
        let kinds = kinds_in.clone();
        el("input")
            .aria_label("Name")
            .value(value.borrow().clone())
            .on("keydown", {
                let kinds = kinds.clone();
                move |event| {
                    kinds
                        .borrow_mut()
                        .push(format!("keydown:{}", event.key.clone().unwrap()))
                }
            })
            .on("input", move |event| {
                kinds.borrow_mut().push("input".to_string());
                *setter.borrow_mut() = event.value.clone().unwrap_or_default();
            })
            .build()
    });
    let input = screen.get_by_role("textbox");
    screen.type_text(&input, "Ada");
    assert_eq!(value.borrow().as_str(), "Ada");
    expect(&screen.get_by_role("textbox")).to_have_value("Ada");
    assert_eq!(
        *kinds.borrow(),
        vec![
            "keydown:A",
            "input",
            "keydown:d",
            "input",
            "keydown:a",
            "input"
        ]
    );
    assert!(screen.has_focus(&input));
}

#[test]
fn type_text_on_static_tree_updates_value_and_appends() {
    let mut screen = render_tree(el("input").value("Hi ").aria_label("greeting").build());
    let input = screen.get_by_role("textbox");
    screen.type_text(&input, "there");
    expect(&screen.get_by_role("textbox")).to_have_value("Hi there");
    screen.clear(&input);
    expect(&screen.get_by_role("textbox")).to_have_value("");
}

#[test]
fn type_into_non_input_is_an_error() {
    let mut screen = render_tree(el("div").child("text").build());
    let div = screen.get_by_text("text");
    assert!(matches!(
        screen.try_type_text(&div, "x"),
        Err(EventError::NotApplicable { .. })
    ));
}

#[test]
fn change_sets_select_value() {
    let chosen = Rc::new(RefCell::new(String::new()));
    let in_handler = chosen.clone();
    let mut screen = render_tree(
        el("select")
            .aria_label("Colour")
            .on("change", move |event| {
                *in_handler.borrow_mut() = event.value.clone().unwrap_or_default();
            })
            .child(el("option").value("red").child("Red").build())
            .child(el("option").value("blue").child("Blue").build())
            .build(),
    );
    let select = screen.get_by_role("combobox");
    screen.change(&select, "blue");
    assert_eq!(chosen.borrow().as_str(), "blue");
    expect(&screen.get_by_role("combobox")).to_have_value("blue");
}

#[test]
fn submit_button_and_enter_submit_the_form() {
    let submits = Rc::new(Cell::new(0));
    let in_component = submits.clone();
    let mut screen = render(move || {
        let submits = in_component.clone();
        el("form")
            .on_named("submit", "save-form", move |_| {
                submits.set(submits.get() + 1);
            })
            .child(el("input").aria_label("Query").build())
            .child(el("button").attr("type", "submit").child("Go").build())
            .build()
    });
    let go = screen.get_by_role_named("button", "Go");
    screen.click(&go);
    assert_eq!(submits.get(), 1);
    screen.assert_fired_handler("save-form");

    let input = screen.get_by_role("textbox");
    screen.key_down(&input, "Enter");
    assert_eq!(submits.get(), 2);
    screen.key_down(&input, "Escape");
    assert_eq!(submits.get(), 2);
}

#[test]
fn named_and_stub_handlers_are_logged() {
    let mut screen = render_tree(
        el("div")
            .child(
                el("button")
                    .handler_id("click", "save")
                    .child("Save")
                    .build(),
            )
            .child(el("button").child("Plain").build())
            .build(),
    );
    let save = screen.get_by_role_named("button", "Save");
    screen.click(&save);
    screen.assert_fired_handler("save");
    screen.assert_fired("click");
    assert_eq!(screen.fired_handler_count("save"), 1);
    assert_eq!(screen.fired_events()[0].tag, "button");

    screen.clear_fired();
    assert_eq!(screen.fired_count("click"), 0);
}

#[test]
fn dispatch_does_not_rerender_but_fire_event_and_act_do() {
    let count = Rc::new(Cell::new(0));
    let in_component = count.clone();
    let mut screen = render(move || {
        let count = in_component.clone();
        el("button")
            .child(format!("{}", count.get()))
            .on_click(move |_| count.set(count.get() + 1))
            .build()
    });
    let button = screen.get_by_role("button");
    screen.dispatch_event(&button, Event::new("click"));
    assert_eq!(count.get(), 1);
    assert_eq!(screen.get_by_role("button").text_content(), "0");

    screen.fire_event(&button, Event::new("click"));
    assert_eq!(screen.get_by_role("button").text_content(), "2");

    screen.act(|_| count.set(10));
    assert_eq!(screen.get_by_role("button").text_content(), "10");
}

#[test]
fn stale_handle_is_reported() {
    let show = Rc::new(Cell::new(true));
    let in_component = show.clone();
    let mut screen = render(move || {
        if in_component.get() {
            el("button").child("Here").build()
        } else {
            el("p").child("Gone").build()
        }
    });
    let button = screen.get_by_role("button");
    screen.act(|_| show.set(false));
    assert!(matches!(
        screen.try_click(&button),
        Err(EventError::StaleElement { .. })
    ));
    screen.assert_not_in_document(&button);
}

#[test]
fn focus_and_blur() {
    let mut screen = render_tree(
        el("input")
            .aria_label("Name")
            .handler_id("focus", "name-focus")
            .handler_id("blur", "name-blur")
            .build(),
    );
    let input = screen.get_by_role("textbox");
    screen.focus(&input);
    assert!(screen.has_focus(&input));
    screen.assert_fired("focus");
    screen.blur(&input);
    assert!(!screen.has_focus(&input));
    screen.assert_fired("blur");
}
