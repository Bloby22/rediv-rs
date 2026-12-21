//! Live-reload client injection and the event stream the browser
//! listens to.
//!
//! The server injects a tiny script into every HTML page it serves.
//! The script opens an `EventSource` on [`ENDPOINT`]; the server
//! pushes a `reload` event after a rebuild or file change and a
//! `build-error` event (shown as an overlay) when a rebuild fails.
//! No polling, no extra dependency: server-sent events are plain HTTP.

/// Path of the server-sent-events stream.
pub const ENDPOINT: &str = "/__rediv/livereload";

/// Script injected before `</body>` in served HTML pages.
pub const CLIENT_SCRIPT: &str = r#"<script data-rediv-livereload>
(function () {
  var source = new EventSource("/__rediv/livereload");
  source.addEventListener("reload", function () { location.reload(); });
  source.addEventListener("build-error", function (event) {
    var overlay = document.getElementById("rediv-error-overlay");
    if (!overlay) {
      overlay = document.createElement("pre");
      overlay.id = "rediv-error-overlay";
      overlay.style.cssText = "position:fixed;inset:auto 1rem 1rem 1rem;z-index:2147483647;" +
        "background:#1a0505;color:#ffb4b4;border:1px solid #ff5555;border-radius:8px;" +
        "padding:1rem;font:13px/1.5 monospace;white-space:pre-wrap;max-height:50vh;overflow:auto";
      document.body.appendChild(overlay);
    }
    overlay.textContent = "Rediv build failed\n\n" + event.data;
  });
  source.addEventListener("connected", function () {
    var overlay = document.getElementById("rediv-error-overlay");
    if (overlay) overlay.remove();
  });
})();
</script>"#;

/// Insert the live-reload client into an HTML document.
///
/// Pages that already contain the client are returned unchanged, so
/// serving a previously injected file never stacks scripts.
pub fn inject(html: &str) -> String {
    if html.contains(ENDPOINT) {
        return html.to_owned();
    }
    match html.rfind("</body>") {
        Some(index) => {
            let mut injected = String::with_capacity(html.len() + CLIENT_SCRIPT.len() + 1);
            injected.push_str(&html[..index]);
            injected.push_str(CLIENT_SCRIPT);
            injected.push('\n');
            injected.push_str(&html[index..]);
            injected
        }
        None => format!("{html}\n{CLIENT_SCRIPT}\n"),
    }
}

/// Format one server-sent event. Multi-line data is split into one
/// `data:` line per line, as the SSE format requires.
pub fn format_event(event: &str, data: &str) -> String {
    let mut formatted = format!("event: {event}\n");
    for line in data.lines() {
        formatted.push_str("data: ");
        formatted.push_str(line);
        formatted.push('\n');
    }
    if data.is_empty() {
        formatted.push_str("data: \n");
    }
    formatted.push('\n');
    formatted
}

#[cfg(test)]
mod tests {
    use super::{CLIENT_SCRIPT, ENDPOINT, format_event, inject};

    #[test]
    fn injects_before_closing_body_once() {
        let html = "<html><body><h1>hi</h1></body></html>";
        let injected = inject(html);
        assert!(injected.contains(CLIENT_SCRIPT));
        assert!(
            injected.find(ENDPOINT).expect("endpoint") < injected.find("</body>").expect("body")
        );
        assert_eq!(inject(&injected), injected, "injection must be idempotent");
    }

    #[test]
    fn injects_into_fragments_without_a_body_tag() {
        assert!(inject("<h1>hi</h1>").contains(CLIENT_SCRIPT));
    }

    #[test]
    fn formats_multiline_events() {
        assert_eq!(
            format_event("build-error", "line one\nline two"),
            "event: build-error\ndata: line one\ndata: line two\n\n"
        );
        assert_eq!(format_event("reload", ""), "event: reload\ndata: \n\n");
    }
}
