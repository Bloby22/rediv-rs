//! Display components: button, badge, alert, card, avatar, progress,
//! spinner, skeleton, divider.

use rediv_ui::{
    Alert, AlertKind, Avatar, Badge, Button, ButtonType, Card, Divider, Orientation, Progress,
    Size, Skeleton, Spinner, Variant, avatar_color, avatar_initials, button_classes,
};

#[test]
fn button_classes_follow_variant_and_size() {
    assert_eq!(
        button_classes(Variant::Danger, Size::Lg),
        "btn btn-danger btn-lg"
    );
    assert_eq!(
        Button::new("Save").to_html(),
        "<button class=\"btn btn-primary btn-md\" type=\"button\">Save</button>"
    );
}

#[test]
fn button_submit_full_width_and_extra_class() {
    let html = Button::new("Send")
        .button_type(ButtonType::Submit)
        .variant(Variant::Ghost)
        .full_width(true)
        .class("mt-4")
        .id("send")
        .to_html();
    assert_eq!(
        html,
        "<button class=\"btn btn-ghost btn-md btn-block mt-4\" type=\"submit\" id=\"send\">Send</button>"
    );
}

#[test]
fn loading_button_is_disabled_busy_and_shows_spinner() {
    let button = Button::new("Saving").loading(true);
    assert!(button.is_disabled());
    let html = button.to_html();
    assert!(html.contains("disabled"), "{html}");
    assert!(html.contains("aria-busy=\"true\""), "{html}");
    assert!(html.contains("is-loading"), "{html}");
    assert!(html.contains("<span class=\"spinner spinner-sm\" aria-hidden=\"true\"></span>"));
    assert!(html.contains("<span class=\"btn-label\">Saving</span>"));
}

#[test]
fn button_label_is_escaped() {
    assert_eq!(
        Button::new("<b>Hi</b>").to_html(),
        "<button class=\"btn btn-primary btn-md\" type=\"button\">&lt;b&gt;Hi&lt;/b&gt;</button>"
    );
}

#[test]
fn badge_variants_pill_and_dot() {
    assert_eq!(
        Badge::new("New").variant(Variant::Success).to_html(),
        "<span class=\"badge badge-success badge-sm badge-pill\">New</span>"
    );
    let html = Badge::new("Live").dot(true).pill(false).to_html();
    assert!(html.contains("badge-neutral"));
    assert!(!html.contains("badge-pill"));
    assert!(html.contains("<span class=\"badge-dot\" aria-hidden=\"true\"></span>Live"));
}

#[test]
fn alert_roles_follow_kind() {
    assert_eq!(AlertKind::Info.role(), "status");
    assert_eq!(AlertKind::Danger.role(), "alert");
    let html = Alert::new("Disk almost full")
        .kind(AlertKind::Warning)
        .title("Heads up")
        .dismissible(true)
        .to_html();
    assert!(
        html.contains("class=\"alert alert-warning\" role=\"alert\""),
        "{html}"
    );
    assert!(html.contains("<p class=\"alert-title\">Heads up</p>"));
    assert!(html.contains("<p class=\"alert-message\">Disk almost full</p>"));
    assert!(html.contains("class=\"alert-close\" type=\"button\" aria-label=\"Dismiss\""));
}

#[test]
fn card_renders_only_set_sections() {
    let html = Card::new()
        .title("Report")
        .subtitle("Q4")
        .body("Numbers went up.")
        .footer("Updated today")
        .elevated(true)
        .to_html();
    assert!(html.contains("class=\"card card-elevated\""), "{html}");
    assert!(html.contains("<h3 class=\"card-title\">Report</h3>"));
    assert!(html.contains("<p class=\"card-subtitle\">Q4</p>"));
    assert!(html.contains("<div class=\"card-body\">Numbers went up.</div>"));
    assert!(html.contains("<div class=\"card-footer\">Updated today</div>"));

    let bare = Card::new().body("Only body").to_html();
    assert!(!bare.contains("card-header"));
    assert!(!bare.contains("card-footer"));
}

#[test]
fn avatar_initials_from_names() {
    assert_eq!(avatar_initials("Ada Lovelace"), "AL");
    assert_eq!(avatar_initials("ada byron lovelace"), "AL");
    assert_eq!(avatar_initials("Michal"), "M");
    assert_eq!(avatar_initials("  "), "?");
    assert_eq!(avatar_initials("émile zola"), "ÉZ");
}

#[test]
fn avatar_color_is_deterministic() {
    assert_eq!(avatar_color("Ada Lovelace"), avatar_color("Ada Lovelace"));
    let html = Avatar::new("Ada Lovelace").to_html();
    assert!(
        html.contains("role=\"img\" aria-label=\"Ada Lovelace\""),
        "{html}"
    );
    assert!(html.contains("background-color:#"), "{html}");
    assert!(html.contains(">AL</span>"), "{html}");
}

#[test]
fn avatar_with_image_uses_img_and_keeps_label() {
    let html = Avatar::new("Ada Lovelace")
        .src("/ada.png")
        .size(Size::Lg)
        .square(true)
        .to_html();
    assert!(html.contains("avatar avatar-lg avatar-square"), "{html}");
    assert!(html.contains("<img class=\"avatar-img\" src=\"/ada.png\" alt=\"\">"));
    assert!(!html.contains("avatar-initials"));
}

#[test]
fn progress_clamps_value_and_percent() {
    let over = Progress::new(150.0).label("Upload");
    assert_eq!(over.percent(), 100.0);
    assert_eq!(over.clamped_value(), 100.0);
    let html = over.show_value(true).to_html();
    assert!(html.contains("role=\"progressbar\""), "{html}");
    assert!(html.contains("aria-valuemin=\"0\" aria-valuemax=\"100\" aria-valuenow=\"100\""));
    assert!(html.contains("aria-label=\"Upload\""));
    assert!(html.contains("style=\"width:100%\""));
    assert!(html.contains("<span class=\"progress-value\">100%</span>"));

    assert_eq!(Progress::new(-5.0).percent(), 0.0);
    assert_eq!(Progress::new(1.0).max(4.0).percent(), 25.0);
    assert_eq!(Progress::new(10.0).max(0.0).percent(), 0.0);
}

#[test]
fn indeterminate_progress_omits_valuenow() {
    let html = Progress::indeterminate().to_html();
    assert!(html.contains("is-indeterminate"), "{html}");
    assert!(!html.contains("aria-valuenow"));
    assert!(!html.contains("style="));
}

#[test]
fn spinner_has_status_role_and_hidden_label() {
    let html = Spinner::new()
        .size(Size::Sm)
        .label("Loading posts")
        .to_html();
    assert!(
        html.contains("role=\"status\" aria-label=\"Loading posts\""),
        "{html}"
    );
    assert!(html.contains("class=\"spinner spinner-sm\" aria-hidden=\"true\""));
    assert!(html.contains("<span class=\"visually-hidden\">Loading posts</span>"));
}

#[test]
fn skeleton_text_lines_and_shapes() {
    let html = Skeleton::text(3).to_html();
    assert_eq!(html.matches("skeleton skeleton-text").count(), 3);
    assert_eq!(html.matches("skeleton-line-short").count(), 1);
    assert!(html.contains("aria-hidden=\"true\""));

    assert!(
        Skeleton::circle()
            .to_html()
            .contains("skeleton skeleton-circle")
    );
    let rect = Skeleton::rect().width("12rem").height("8rem").to_html();
    assert!(rect.contains("style=\"width:12rem;height:8rem\""), "{rect}");
    // lines clamp to at least 1
    assert_eq!(
        Skeleton::text(0).to_html().matches("skeleton-text").count(),
        1
    );
}

#[test]
fn divider_orientation_and_label() {
    assert_eq!(
        Divider::new().label("or").to_html(),
        "<div class=\"divider divider-horizontal has-label\" role=\"separator\" \
         aria-orientation=\"horizontal\"><span class=\"divider-label\">or</span></div>"
    );
    let vertical = Divider::vertical().to_html();
    assert!(vertical.contains("divider-vertical"));
    assert!(vertical.contains("aria-orientation=\"vertical\""));
    assert_eq!(Orientation::Horizontal.as_str(), "horizontal");
}
