//! A native showcase: render a small page of components to HTML,
//! drive the pure state logic (tabs keyboard, pagination, toasts),
//! and print the theme variables.
//!
//! Run with `cargo run -p rediv-ui --example showcase`.

use rediv_ui::{
    Accordion, AccordionItem, Alert, AlertKind, Avatar, Badge, Breadcrumb, BreadcrumbItem, Button,
    Card, Checkbox, Field, Input, InputType, Modal, ModalState, Pagination, Progress, Size, Switch,
    TabsState, Theme, ToastQueue, Variant,
};

fn main() {
    // Theme tokens -> CSS custom properties (light on :root, dark
    // under [data-theme="dark"] in the combined stylesheet).
    println!("/* theme variables (light) */");
    print!("{}", Theme::light().css_variables());
    println!(
        "/* combined stylesheet: {} bytes of CSS */\n",
        Theme::combined_stylesheet().len()
    );

    // Components render to HTML on any target — no browser needed.
    println!("<header>");
    println!("  {}", Avatar::new("Ada Lovelace").size(Size::Lg).to_html());
    println!(
        "  {}",
        Badge::new("Pro")
            .variant(Variant::Success)
            .dot(true)
            .to_html()
    );
    println!(
        "  {}",
        Breadcrumb::new([
            BreadcrumbItem::link("Home", "/"),
            BreadcrumbItem::link("Settings", "/settings"),
            BreadcrumbItem::new("Profile"),
        ])
        .to_html()
    );
    println!("</header>");

    println!(
        "{}",
        Alert::new("Your trial ends in 3 days.")
            .kind(AlertKind::Warning)
            .title("Heads up")
            .dismissible(true)
            .to_html()
    );

    println!(
        "{}",
        Card::new()
            .title("Weekly report")
            .subtitle("Generated Monday")
            .body("Signups are up 12% week over week.")
            .footer("Source: analytics")
            .elevated(true)
            .to_html()
    );

    // Field wires the error to the input with aria-describedby.
    println!(
        "{}",
        Field::new(
            "email",
            "Email",
            Input::new()
                .id("email")
                .input_type(InputType::Email)
                .value("ada@")
                .required(true)
                .spec(),
        )
        .hint("We never share it")
        .error("That email looks incomplete")
        .required(true)
        .to_html()
    );
    println!(
        "{}",
        Checkbox::new()
            .label("Email me product updates")
            .checked(true)
            .to_html()
    );
    println!(
        "{}",
        Switch::new()
            .label("Two-factor authentication")
            .checked(true)
            .to_html()
    );
    println!("{}", Button::new("Save changes").size(Size::Lg).to_html());
    println!("{}", Button::new("Saving").loading(true).to_html());
    println!(
        "{}",
        Progress::new(72.0)
            .label("Uploading photo")
            .show_value(true)
            .to_html()
    );

    println!(
        "{}",
        Accordion::new([
            AccordionItem::new("Shipping", "Ships within 2 business days."),
            AccordionItem::new("Returns", "30 days, no questions asked."),
        ])
        .open(0)
        .to_html()
    );

    // Pure state logic, driven without a DOM.
    let mut tabs = TabsState::with_disabled(4, [1]);
    tabs.handle_key("ArrowRight"); // skips the disabled tab
    println!(
        "\ntabs: ArrowRight from 0 (1 disabled) -> selected {:?}",
        tabs.selected()
    );
    tabs.handle_key("End");
    println!("tabs: End -> selected {:?}", tabs.selected());

    println!(
        "pagination page 5 of 10: {}",
        Pagination::new(5, 10).to_html()
    );

    let mut modal = ModalState::new();
    modal.open();
    println!(
        "modal open: {}",
        Modal::new("Delete file?")
            .state(&modal)
            .body("This cannot be undone.")
            .to_html()
    );
    println!(
        "modal Escape handled: {}, open now: {}",
        modal.handle_key("Escape"),
        modal.is_open()
    );

    // Toast expiry against an injected clock.
    let mut toasts = ToastQueue::new();
    toasts.push(AlertKind::Success, "Saved", 0);
    toasts.push_with_ttl(AlertKind::Warning, "Storage almost full", 0, None);
    println!("toasts at t=0: {}", toasts.to_html());
    let expired = toasts.expire(5_000);
    println!(
        "expired at t=5000ms: {expired:?}, remaining: {}",
        toasts.len()
    );
}
