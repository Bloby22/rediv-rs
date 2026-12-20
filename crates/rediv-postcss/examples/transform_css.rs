//! Run the preset pipeline (plus import and minify) over a small sheet.
//!
//! `cargo run -p rediv-postcss --example transform_css`

use rediv_postcss::{ImportPlugin, MinifyPlugin, Processor};

fn main() {
    let css = r#"
        @import "reset.css";
        @custom-media --small (max-width: 600px);
        :root { --brand: #7c3aed; }
        .card {
            color: var(--brand);
            user-select: none;
            &:hover { color: blue; }
            @media (--small) { display: none; }
        }
    "#;

    let out = Processor::preset()
        .use_plugin(ImportPlugin::new().add("reset.css", "* { margin: 0; }"))
        .process(css)
        .expect("preset pipeline");
    // Import runs after the preset here only to keep the example short;
    // in real code, add it first so imported rules get transformed too.
    println!("{}", out.css);
    for warning in &out.warnings {
        eprintln!("warning: {warning}");
    }

    let minified = Processor::preset()
        .use_plugin(MinifyPlugin::new())
        .process(css)
        .expect("minified pipeline");
    println!("minified:\n{}", minified.css);
}
