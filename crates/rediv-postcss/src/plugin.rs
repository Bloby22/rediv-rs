//! The plugin pipeline: a [`Processor`] parses CSS once, runs each plugin
//! over the tree in order, then prints the result.

use crate::ast::Stylesheet;
use crate::error::{Error, Warning};
use crate::parser::parse;
use crate::printer::{Options, print};

/// Shared state handed to every plugin: collect warnings here, and flip
/// `options.minify` to ask for minified output (the minify plugin does).
#[derive(Debug, Default)]
pub struct Context {
    pub warnings: Vec<Warning>,
    pub options: Options,
}

impl Context {
    pub fn warn(&mut self, plugin: &str, message: impl Into<String>, line: usize, column: usize) {
        self.warnings
            .push(Warning::new(plugin, message, line, column));
    }
}

/// A PostCSS-style plugin: transform the tree in place.
pub trait Plugin {
    fn name(&self) -> &str;

    fn process(&self, sheet: &mut Stylesheet, ctx: &mut Context) -> Result<(), Error>;
}

/// A plugin made from a closure, for one-off transforms.
pub struct FnPlugin<F> {
    name: String,
    func: F,
}

/// Build a plugin from a closure:
///
/// ```
/// use rediv_postcss::{plugin_fn, Processor};
///
/// let shout = plugin_fn("shout", |sheet, _ctx| {
///     sheet.walk_declarations_mut(&mut |decl| {
///         if decl.prop == "color" {
///             decl.value = decl.value.to_uppercase();
///         }
///     });
///     Ok(())
/// });
/// let out = Processor::new().use_plugin(shout).process(".a { color: red; }").unwrap();
/// assert!(out.css.contains("RED"));
/// ```
pub fn plugin_fn<F>(name: impl Into<String>, func: F) -> FnPlugin<F>
where
    F: Fn(&mut Stylesheet, &mut Context) -> Result<(), Error>,
{
    FnPlugin {
        name: name.into(),
        func,
    }
}

impl<F> Plugin for FnPlugin<F>
where
    F: Fn(&mut Stylesheet, &mut Context) -> Result<(), Error>,
{
    fn name(&self) -> &str {
        &self.name
    }

    fn process(&self, sheet: &mut Stylesheet, ctx: &mut Context) -> Result<(), Error> {
        (self.func)(sheet, ctx)
    }
}

/// The result of processing: printed CSS plus any plugin warnings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    pub css: String,
    pub warnings: Vec<Warning>,
}

/// Runs plugins over parsed CSS, in the order they were added.
#[derive(Default)]
pub struct Processor {
    plugins: Vec<Box<dyn Plugin>>,
    options: Options,
}

impl Processor {
    pub fn new() -> Self {
        Self::default()
    }

    /// A preset like postcss-preset-env's common transforms: nesting,
    /// custom media queries, custom properties (preserved, so runtime
    /// theming still works) and vendor prefixes.
    pub fn preset() -> Self {
        use crate::plugins::{
            AutoprefixerPlugin, CustomMediaPlugin, CustomPropertiesPlugin, NestingPlugin,
        };
        Self::new()
            .use_plugin(NestingPlugin::new())
            .use_plugin(CustomMediaPlugin::new())
            .use_plugin(CustomPropertiesPlugin::new().preserve(true))
            .use_plugin(AutoprefixerPlugin::new())
    }

    pub fn use_plugin(mut self, plugin: impl Plugin + 'static) -> Self {
        self.plugins.push(Box::new(plugin));
        self
    }

    pub fn options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }

    pub fn minify(mut self, minify: bool) -> Self {
        self.options.minify = minify;
        self
    }

    /// Parse, transform and print `css`.
    pub fn process(&self, css: &str) -> Result<Output, Error> {
        let mut sheet = parse(css)?;
        self.process_stylesheet(&mut sheet)
    }

    /// Transform an already-parsed stylesheet and print it.
    pub fn process_stylesheet(&self, sheet: &mut Stylesheet) -> Result<Output, Error> {
        let mut ctx = Context {
            warnings: Vec::new(),
            options: self.options,
        };
        for plugin in &self.plugins {
            plugin.process(sheet, &mut ctx)?;
        }
        Ok(Output {
            css: print(sheet, ctx.options),
            warnings: ctx.warnings,
        })
    }
}
