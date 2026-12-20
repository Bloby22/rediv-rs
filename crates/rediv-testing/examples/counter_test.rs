//! A native component test as a runnable program: counter, form,
//! fake timers and a mock, no browser involved.
//!
//! Run with: `cargo run -p rediv-testing --example counter_test`

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rediv_testing::{FakeTimers, MockFn, contains, el, expect, render};

fn main() {
    // --- a counter component, tested through role queries + clicks ---
    let count = Rc::new(Cell::new(0));
    let in_component = count.clone();
    let mut screen = render(move || {
        let count = in_component.clone();
        el("div")
            .child(el("h1").child("Counter").build())
            .child(
                el("button")
                    .class("primary")
                    .child(format!("Clicked {} times", count.get()))
                    .on_click(move |_| count.set(count.get() + 1))
                    .build(),
            )
            .build()
    });

    let button = screen.get_by_role_named("button", contains("Clicked"));
    screen.click(&button);
    screen.click(&button);
    screen.click(&button);
    expect(&screen.get_by_role("button")).to_have_text_content("Clicked 3 times");
    println!("counter ok:\n{}\n", screen.debug());

    // --- a form: label query, typing, submit, mock assertion ---
    let saved = MockFn::<String, ()>::stub(());
    let name = Rc::new(RefCell::new(String::new()));
    let in_component = name.clone();
    let saved_in = saved.clone();
    let mut screen = render(move || {
        let name = in_component.clone();
        let setter = name.clone();
        let saved = saved_in.clone();
        let current = name.borrow().clone();
        el("form")
            .on("submit", move |_| saved.call(current.clone()))
            .child(el("label").attr("for", "name").child("Name").build())
            .child(
                el("input")
                    .id("name")
                    .value(name.borrow().clone())
                    .on("input", move |event| {
                        *setter.borrow_mut() = event.value.clone().unwrap_or_default();
                    })
                    .build(),
            )
            .child(el("button").attr("type", "submit").child("Save").build())
            .build()
    });

    let input = screen.get_by_label_text("Name");
    screen.type_text(&input, "Ada");
    let save = screen.get_by_role_named("button", "Save");
    screen.click(&save);
    saved.assert_called_times(1);
    saved.assert_called_with(&"Ada".to_string());
    println!("form ok: saved {:?}", saved.calls());

    // --- fake timers: deterministic, no sleeping ---
    let timers = FakeTimers::new();
    let ticks = Rc::new(Cell::new(0));
    let in_timer = ticks.clone();
    timers.set_interval(250, move || in_timer.set(in_timer.get() + 1));
    timers.advance(1_000);
    assert_eq!(ticks.get(), 4);
    println!("timers ok: {} ticks at {}ms", ticks.get(), timers.now());

    println!("\nall example checks passed");
}
