//! Compiling a directory of templates, as a build script does.

#![cfg(feature = "compiler")]

use std::path::PathBuf;

use rediv::compiler::build::compile_dir;

fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("rediv-rsx-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("src/ui")).expect("fixture");
    root
}

#[test]
fn compiles_nested_templates_and_drops_deleted_ones() {
    let root = fixture("ok");
    let (src, out) = (root.join("src"), root.join("out"));
    std::fs::write(src.join("app.rsx"), "fn a() { <p/> }").expect("write");
    std::fs::write(src.join("ui/card.rsx"), "fn b() { <b/> }").expect("write");
    std::fs::write(src.join("lib.rs"), "not a template").expect("write");

    let written = compile_dir(&src, &out).expect("compile");
    assert_eq!(
        written,
        [out.join("app.rsx.rs"), out.join("ui/card.rsx.rs")]
    );

    std::fs::remove_file(src.join("app.rsx")).expect("remove");
    compile_dir(&src, &out).expect("compile again");
    assert!(!out.join("app.rsx.rs").exists());
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn reports_every_broken_template() {
    let root = fixture("broken");
    let src = root.join("src");
    std::fs::write(src.join("a.rsx"), "fn a() { <p> }").expect("write");
    std::fs::write(src.join("ui/b.rsx"), "fn b() { <b></i> }").expect("write");

    let error = compile_dir(&src, &root.join("out")).expect_err("broken");
    assert!(
        error.contains("a.rsx") && error.contains("b.rsx"),
        "{error}"
    );
    std::fs::remove_dir_all(root).expect("cleanup");
}
