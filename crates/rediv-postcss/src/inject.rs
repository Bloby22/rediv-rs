//! Runtime stylesheet injection through the Rediv runtime (wasm32).

use crate::error::Error;
use crate::plugin::{Output, Processor};

/// Process `css` with the preset pipeline and inject the result into the
/// document as `<style id="rediv-postcss">`, replacing any previous
/// injection.
pub fn install(css: &str) -> Result<Output, Error> {
    install_with(&Processor::preset(), css)
}

/// [`install`] with a custom [`Processor`].
pub fn install_with(processor: &Processor, css: &str) -> Result<Output, Error> {
    let output = processor.process(css)?;
    rediv::runtime::css::inject_style("rediv-postcss", &output.css)
        .map_err(|_| Error::message("failed to inject the rediv-postcss stylesheet"))?;
    Ok(output)
}
