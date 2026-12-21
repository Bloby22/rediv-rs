//! HTML entry point stage.
//!
//! A project `index.html` (or `public/index.html`) is kept as the page
//! shell and only its bundle reference is pointed at `pkg/<name>.js`.
//! Without one, a minimal shell that imports and starts the bundle is
//! generated. The old generated shell loaded `/main.js`, which the
//! build never produced.

use std::path::Path;

use crate::error::Result;

pub fn write_index(
    output: &Path,
    title: &str,
    bundle_stem: &str,
    project_root: &Path,
) -> Result<()> {
    if let Some(parent) = output.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let custom = [
        project_root.join("index.html"),
        project_root.join("public/index.html"),
    ]
    .into_iter()
    .find(|path| path.is_file());
    let html = match custom {
        Some(path) => point_at_bundle(&std::fs::read_to_string(path)?, bundle_stem),
        None => generated_index(title, bundle_stem),
    };
    std::fs::write(output, html)?;
    Ok(())
}

fn generated_index(title: &str, bundle_stem: &str) -> String {
    let title = title
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;");
    format!(
        "<!doctype html>\n<html lang=\"en\">\n  <head>\n    <meta charset=\"utf-8\" />\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n    <title>{title}</title>\n  </head>\n  <body>\n    <div id=\"root\"></div>\n    <script type=\"module\">\n      import init from \"./pkg/{bundle_stem}.js\";\n      await init();\n    </script>\n  </body>\n</html>\n"
    )
}

/// Rewrite the bundle reference in a hand-written shell. Recognised
/// forms: `./pkg/<old>.js`, `/pkg/<old>.js`, `pkg/<old>.js` and the
/// legacy `./main.js` / `/main.js`. Other scripts are left alone.
pub fn point_at_bundle(html: &str, bundle_stem: &str) -> String {
    let target = format!("./pkg/{bundle_stem}.js");
    let mut result = html
        .replace("\"/main.js\"", &format!("\"{target}\""))
        .replace("'./main.js'", &format!("'{target}'"))
        .replace("\"./main.js\"", &format!("\"{target}\""))
        .replace("'/main.js'", &format!("'{target}'"));
    // Replace the first pkg/*.js reference, whatever stem it used.
    if let Some(start) = result.find("pkg/") {
        if let Some(end_offset) = result[start..].find(".js") {
            let end = start + end_offset + 3;
            let prefix_start = if result[..start].ends_with("./") {
                start - 2
            } else if result[..start].ends_with('/') {
                start - 1
            } else {
                start
            };
            result.replace_range(prefix_start..end, &target);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::{generated_index, point_at_bundle};

    #[test]
    fn generated_index_loads_the_real_bundle() {
        let html = generated_index("My <App>", "my_app");
        assert!(html.contains("./pkg/my_app.js"));
        assert!(html.contains("My &lt;App&gt;"));
        assert!(!html.contains("main.js"));
    }

    #[test]
    fn custom_index_keeps_its_shell_and_gets_the_bundle() {
        let html = "<title>VJ</title><script>import init from \"./pkg/old_name.js\";</script><script src=\"/analytics.js\"></script>";
        let rewritten = point_at_bundle(html, "vj_scut_portfolio");
        assert!(rewritten.contains("./pkg/vj_scut_portfolio.js"));
        assert!(rewritten.contains("/analytics.js"));
        assert!(point_at_bundle("<script src=\"/main.js\">", "app").contains("./pkg/app.js"));
    }
}
