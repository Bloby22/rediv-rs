//! Compile a small SCSS sheet with a module, a mixin and a loop.
//!
//! `cargo run -p rediv-sass --example compile_scss`

use rediv_sass::{Compiler, Style};

fn main() {
    let theme = r#"
        $brand: #7c3aed !default;
        @mixin chip($pad: 8px) {
            background: $brand;
            padding: $pad;
            border-radius: 999px;
        }
    "#;
    let scss = r#"
        @use "theme" with ($brand: #2563eb);
        .card {
            color: theme.$brand;
            @include theme.chip(12px);
            &:hover { color: lighten(theme.$brand, 10%); }
        }
        @for $i from 1 through 3 {
            .mt-#{$i} { margin-top: $i * 4px; }
        }
    "#;

    let compiler = Compiler::new().add_source("_theme.scss", theme);
    let out = compiler.compile(scss).expect("compile scss");
    println!("{}", out.css);

    let compressed = compiler
        .style(Style::Compressed)
        .compile(scss)
        .expect("compile compressed");
    println!("compressed:\n{}", compressed.css);
}
