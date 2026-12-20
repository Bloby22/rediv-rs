//! Runtime stylesheet injection through the Rediv runtime (wasm32).

use crate::error::Error;
use crate::{Compiler, Output};

/// Compile `scss` and inject the CSS into the document as
/// `<style id="rediv-sass">`, replacing any previous injection.
pub fn install(scss: &str) -> Result<Output, Error> {
    install_with(&Compiler::new(), scss)
}

/// [`install`] with a configured [`Compiler`] (sources, style).
pub fn install_with(compiler: &Compiler, scss: &str) -> Result<Output, Error> {
    let output = compiler.compile(scss)?;
    rediv::runtime::css::inject_style("rediv-sass", &output.css)
        .map_err(|_| Error::message("failed to inject the rediv-sass stylesheet"))?;
    Ok(output)
}
