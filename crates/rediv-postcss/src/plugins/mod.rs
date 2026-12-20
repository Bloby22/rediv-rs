//! Built-in plugins, modelled on the PostCSS ecosystem:
//! nesting (postcss-nested), custom media (postcss-custom-media), custom
//! properties (postcss-custom-properties), autoprefixer, import
//! (postcss-import) and minify (cssnano's safe transforms).

pub mod autoprefixer;
pub mod custom_media;
pub mod custom_properties;
pub mod import;
pub mod minify;
pub mod nesting;

pub use autoprefixer::AutoprefixerPlugin;
pub use custom_media::CustomMediaPlugin;
pub use custom_properties::CustomPropertiesPlugin;
pub use import::ImportPlugin;
pub use minify::MinifyPlugin;
pub use nesting::NestingPlugin;
