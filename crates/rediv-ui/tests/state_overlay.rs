//! Modal state/rendering and the toast queue with injected time.

use rediv_ui::{AlertKind, Modal, ModalState, ToastQueue};

#[test]
fn modal_state_open_close_toggle() {
    let mut state = ModalState::new();
    assert!(!state.is_open());
    state.open();
    assert!(state.is_open());
    assert!(!state.toggle());
    assert!(state.toggle());
    state.close();
    assert!(!state.is_open());
    assert!(ModalState::new().open_initially().is_open());
}

#[test]
fn modal_escape_and_backdrop_dismissal_rules() {
    let mut state = ModalState::new().open_initially();
    assert!(!state.handle_key("Enter"));
    assert!(state.is_open());
    assert!(state.handle_key("Escape"));
    assert!(!state.is_open());
    // Escape on a closed modal does nothing.
    assert!(!state.handle_key("Escape"));

    let mut stubborn = ModalState::new()
        .open_initially()
        .close_on_escape(false)
        .close_on_backdrop(false);
    assert!(!stubborn.handle_key("Escape"));
    assert!(!stubborn.handle_backdrop_click());
    assert!(stubborn.is_open());
    stubborn.close();
    assert!(!stubborn.is_open());

    let mut backdrop = ModalState::new().open_initially();
    assert!(backdrop.handle_backdrop_click());
    assert!(!backdrop.is_open());
}

#[test]
fn modal_renders_dialog_aria_and_hidden_when_closed() {
    let closed = Modal::new("Delete file?")
        .body("This cannot be undone.")
        .to_html();
    assert!(
        closed.starts_with("<div class=\"modal-backdrop\" hidden>"),
        "{closed}"
    );
    assert!(closed.contains("role=\"dialog\" aria-modal=\"true\" aria-labelledby=\"modal-title\""));
    assert!(closed.contains("<h2 class=\"modal-title\" id=\"modal-title\">Delete file?</h2>"));
    assert!(closed.contains("class=\"modal-close\" type=\"button\" aria-label=\"Close\""));
    assert!(closed.contains("<div class=\"modal-body\"><p>This cannot be undone.</p></div>"));

    let state = ModalState::new().open_initially();
    let open = Modal::new("Hi").state(&state).id("greeting").to_html();
    assert!(!open.contains("hidden"), "{open}");
    assert!(open.contains("aria-labelledby=\"greeting-title\""));
}

#[test]
fn toast_push_dismiss_and_ids_never_reuse() {
    let mut queue = ToastQueue::new();
    let first = queue.push(AlertKind::Success, "Saved", 1_000);
    let second = queue.push(AlertKind::Info, "Synced", 1_100);
    assert_eq!((first, second), (1, 2));
    assert_eq!(queue.len(), 2);
    assert!(queue.dismiss(first));
    assert!(!queue.dismiss(first)); // already gone
    let third = queue.push(AlertKind::Info, "Again", 1_200);
    assert_eq!(third, 3);
    assert_eq!(queue.toasts()[0].message, "Synced");
}

#[test]
fn toast_expiry_uses_injected_time() {
    let mut queue = ToastQueue::new();
    let short = queue.push_with_ttl(AlertKind::Info, "Short", 0, Some(1_000));
    let sticky = queue.push_with_ttl(AlertKind::Warning, "Sticky", 0, None);
    let default_ttl = queue.push(AlertKind::Success, "Default", 0);

    assert!(queue.expire(999).is_empty());
    assert_eq!(queue.expire(1_000), vec![short]); // inclusive boundary
    assert_eq!(queue.len(), 2);
    assert_eq!(queue.expire(5_000), vec![default_ttl]);
    // Sticky toast survives any clock.
    assert!(queue.expire(u64::MAX).is_empty());
    assert_eq!(queue.toasts()[0].id, sticky);
    assert_eq!(queue.toasts()[0].expires_at_ms(), None);
}

#[test]
fn toast_queue_capacity_drops_oldest() {
    let mut queue = ToastQueue::with_capacity(2);
    queue.push(AlertKind::Info, "one", 0);
    queue.push(AlertKind::Info, "two", 0);
    queue.push(AlertKind::Info, "three", 0);
    assert_eq!(queue.len(), 2);
    assert_eq!(queue.toasts()[0].message, "two");
    queue.clear();
    assert!(queue.is_empty());
}

#[test]
fn toast_region_renders_live_region_and_dismiss_buttons() {
    let mut queue = ToastQueue::new();
    queue.push_with_title(
        AlertKind::Danger,
        "Upload failed",
        "File too large",
        0,
        None,
    );
    queue.push(AlertKind::Success, "Saved", 0);
    let html = queue.to_html();
    assert!(
        html.starts_with("<div class=\"toast-region\" aria-live=\"polite\" aria-atomic=\"false\">"),
        "{html}"
    );
    assert!(html.contains("class=\"toast toast-danger\" role=\"alert\" data-toast-id=\"1\""));
    assert!(html.contains("<strong class=\"toast-title\">Upload failed</strong>"));
    assert!(html.contains("<span class=\"toast-message\">File too large</span>"));
    assert!(html.contains("class=\"toast toast-success\" role=\"status\" data-toast-id=\"2\""));
    assert!(html.contains("data-dismiss=\"1\""));
    assert!(html.contains("data-dismiss=\"2\""));
}
