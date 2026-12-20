//! Theme customisation for CSS generation.

use std::collections::BTreeMap;

/// How the `dark:` variant is activated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DarkMode {
    /// `@media (prefers-color-scheme: dark)` — the Tailwind default.
    #[default]
    Media,
    /// A `.dark` class on an ancestor element.
    Class,
}

/// Customisation points for [`crate::generate`].
///
/// The defaults match Tailwind CSS v4: the upstream colour palette, a
/// `0.25rem` spacing step and the `sm/md/lg/xl/2xl` breakpoints.
#[derive(Clone, Debug)]
pub struct Theme {
    /// Extra or overriding colours, by utility name (for example
    /// `"brand-500"` or `"brand"`), as any CSS colour value.
    pub colors: BTreeMap<String, String>,
    /// One spacing step in `rem`; `p-4` is four steps.
    pub spacing_rem: f64,
    /// Breakpoint name to minimum width in `rem`.
    pub breakpoints: BTreeMap<String, f64>,
    /// How `dark:` is activated.
    pub dark_mode: DarkMode,
}

impl Default for Theme {
    fn default() -> Self {
        let breakpoints = [
            ("sm", 40.0),
            ("md", 48.0),
            ("lg", 64.0),
            ("xl", 80.0),
            ("2xl", 96.0),
        ]
        .into_iter()
        .map(|(name, width)| (name.to_string(), width))
        .collect();
        Self {
            colors: BTreeMap::new(),
            spacing_rem: 0.25,
            breakpoints,
            dark_mode: DarkMode::Media,
        }
    }
}

impl Theme {
    /// The default Tailwind v4 theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add or override a colour usable as `bg-<name>`, `text-<name>`, …
    pub fn color(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.colors.insert(name.into(), value.into());
        self
    }

    /// Change the spacing step, in `rem`.
    pub fn spacing_rem(mut self, rem: f64) -> Self {
        self.spacing_rem = rem;
        self
    }

    /// Add or override a breakpoint, minimum width in `rem`.
    pub fn breakpoint(mut self, name: impl Into<String>, min_width_rem: f64) -> Self {
        self.breakpoints.insert(name.into(), min_width_rem);
        self
    }

    /// Choose how the `dark:` variant is activated.
    pub fn dark_mode(mut self, mode: DarkMode) -> Self {
        self.dark_mode = mode;
        self
    }

    /// Resolve a colour name to a CSS value: theme colours first, then the
    /// special names, then the upstream palette.
    pub fn resolve_color(&self, name: &str) -> Option<String> {
        if let Some(value) = self.colors.get(name) {
            return Some(value.clone());
        }
        let special = match name {
            "black" => Some("#000"),
            "white" => Some("#fff"),
            "transparent" => Some("transparent"),
            "current" => Some("currentColor"),
            "inherit" => Some("inherit"),
            _ => None,
        };
        if let Some(value) = special {
            return Some(value.to_string());
        }
        crate::palette::color(name).map(str::to_string)
    }
}
