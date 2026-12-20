//! Building class strings with conflict resolution.
//!
//! [`Classes`] collects utility classes and resolves conflicts the way
//! tailwind-merge does: when two classes set the same property under the
//! same variants, the later one wins and the earlier one is dropped.
//! Broader utilities also subsume narrower ones added before them, so
//! `px-2` followed by `p-4` keeps only `p-4`, while `p-4` followed by
//! `px-2` keeps both (the narrower one refines the broader).

use std::fmt;

/// A set of utility classes with conflicts resolved, ready for
/// `El::class(...)` or an HTML `class` attribute.
///
/// ```
/// use rediv_tailwind::Classes;
///
/// let classes = Classes::new()
///     .add("flex items-center p-2")
///     .add_if(true, "bg-red-500")
///     .add("p-4 hover:bg-blue-500");
/// assert_eq!(classes.to_string(), "flex items-center bg-red-500 p-4 hover:bg-blue-500");
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Classes {
    list: Vec<String>,
}

impl Classes {
    /// An empty class set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add one or more whitespace-separated classes, resolving conflicts
    /// against everything added so far.
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, classes: impl AsRef<str>) -> Self {
        for class in classes.as_ref().split_whitespace() {
            self.push(class);
        }
        self
    }

    /// Add classes only when `enabled` is true.
    pub fn add_if(self, enabled: bool, classes: impl AsRef<str>) -> Self {
        if enabled { self.add(classes) } else { self }
    }

    /// Add classes when present.
    pub fn add_option(self, classes: Option<impl AsRef<str>>) -> Self {
        match classes {
            Some(classes) => self.add(classes),
            None => self,
        }
    }

    /// Merge another class set into this one; the other set wins conflicts.
    pub fn merge(self, other: Classes) -> Self {
        self.add(other.to_string())
    }

    /// The resolved classes, in the order they were last set.
    pub fn as_slice(&self) -> &[String] {
        &self.list
    }

    /// Whether no classes are set.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    fn push(&mut self, class: &str) {
        if self.list.iter().any(|existing| existing == class) {
            return;
        }
        if let Some((variants, group)) = conflict_key(class) {
            self.list.retain(|existing| match conflict_key(existing) {
                Some((existing_variants, existing_group)) => {
                    !(existing_variants == variants && subsumes(group, existing_group))
                }
                None => true,
            });
        }
        self.list.push(class.to_string());
    }
}

impl fmt::Display for Classes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.list.join(" "))
    }
}

impl From<Classes> for String {
    fn from(classes: Classes) -> Self {
        classes.to_string()
    }
}

impl From<&str> for Classes {
    fn from(classes: &str) -> Self {
        Classes::new().add(classes)
    }
}

/// Build a [`Classes`] set from strings, conditionals and options.
///
/// ```
/// use rediv_tailwind::cx;
///
/// let active = true;
/// let classes = cx!("flex p-2", (active, "bg-red-500"), Some("m-1"), "p-4");
/// assert_eq!(classes.to_string(), "flex bg-red-500 m-1 p-4");
/// ```
#[macro_export]
macro_rules! cx {
    () => { $crate::Classes::new() };
    ($($part:expr),+ $(,)?) => {{
        let mut classes = $crate::Classes::new();
        $(classes = $crate::IntoClasses::into_classes($part, classes);)+
        classes
    }};
}

/// Types [`cx!`] accepts as a part.
pub trait IntoClasses {
    /// Add this part to `classes`.
    fn into_classes(self, classes: Classes) -> Classes;
}

impl IntoClasses for &str {
    fn into_classes(self, classes: Classes) -> Classes {
        classes.add(self)
    }
}

impl IntoClasses for String {
    fn into_classes(self, classes: Classes) -> Classes {
        classes.add(self)
    }
}

impl IntoClasses for Classes {
    fn into_classes(self, classes: Classes) -> Classes {
        classes.merge(self)
    }
}

impl<T: AsRef<str>> IntoClasses for (bool, T) {
    fn into_classes(self, classes: Classes) -> Classes {
        classes.add_if(self.0, self.1)
    }
}

impl<T: AsRef<str>> IntoClasses for Option<T> {
    fn into_classes(self, classes: Classes) -> Classes {
        classes.add_option(self)
    }
}

/// Split a class into its variant prefix (`hover:md:`) and base utility,
/// respecting `[...]` arbitrary values that may contain colons.
pub(crate) fn split_variants(class: &str) -> (String, &str) {
    let mut depth = 0usize;
    let mut last_colon = None;
    for (index, ch) in class.char_indices() {
        match ch {
            '[' => depth += 1,
            ']' => depth = depth.saturating_sub(1),
            ':' if depth == 0 => last_colon = Some(index),
            _ => {}
        }
    }
    match last_colon {
        Some(index) => (class[..=index].to_string(), &class[index + 1..]),
        None => (String::new(), class),
    }
}

/// The conflict group of a class: `(variant prefix, group)`, or `None` for
/// classes that never conflict (custom class names).
fn conflict_key(class: &str) -> Option<(String, &'static str)> {
    let (variants, base) = split_variants(class);
    let base = base.strip_suffix('!').unwrap_or(base);
    let base = base.strip_prefix('-').unwrap_or(base);
    group_of(base).map(|group| (variants, group))
}

/// Does adding a class of group `new` remove an earlier class of group
/// `existing`?
fn subsumes(new: &str, existing: &str) -> bool {
    if new == existing {
        return true;
    }
    let children: &[&str] = match new {
        "p" => &["px", "py", "pt", "pr", "pb", "pl", "ps", "pe"],
        "px" => &["pl", "pr", "ps", "pe"],
        "py" => &["pt", "pb"],
        "m" => &["mx", "my", "mt", "mr", "mb", "ml", "ms", "me"],
        "mx" => &["ml", "mr", "ms", "me"],
        "my" => &["mt", "mb"],
        "inset" => &["inset-x", "inset-y", "top", "right", "bottom", "left"],
        "inset-x" => &["left", "right"],
        "inset-y" => &["top", "bottom"],
        "gap" => &["gap-x", "gap-y"],
        "size" => &["w", "h"],
        "overflow" => &["overflow-x", "overflow-y"],
        "rounded" => &[
            "rounded-t",
            "rounded-r",
            "rounded-b",
            "rounded-l",
            "rounded-tl",
            "rounded-tr",
            "rounded-br",
            "rounded-bl",
        ],
        "border-w" => &[
            "border-x-w",
            "border-y-w",
            "border-t-w",
            "border-r-w",
            "border-b-w",
            "border-l-w",
        ],
        "scale" => &["scale-x", "scale-y"],
        _ => &[],
    };
    children.contains(&existing)
}

/// Map a base utility (no variants) to its conflict group.
fn group_of(base: &str) -> Option<&'static str> {
    // Exact-name utilities first.
    let exact = match base {
        "block" | "inline-block" | "inline" | "flex" | "inline-flex" | "grid" | "inline-grid"
        | "hidden" | "contents" | "table" | "list-item" | "flow-root" => Some("display"),
        "static" | "fixed" | "absolute" | "relative" | "sticky" => Some("position"),
        "visible" | "invisible" | "collapse" => Some("visibility"),
        "flex-row" | "flex-row-reverse" | "flex-col" | "flex-col-reverse" => Some("flex-direction"),
        "flex-wrap" | "flex-wrap-reverse" | "flex-nowrap" => Some("flex-wrap"),
        "flex-1" | "flex-auto" | "flex-initial" | "flex-none" => Some("flex"),
        "grow" | "grow-0" => Some("grow"),
        "shrink" | "shrink-0" => Some("shrink"),
        "italic" | "not-italic" => Some("font-style"),
        "uppercase" | "lowercase" | "capitalize" | "normal-case" => Some("text-transform"),
        "underline" | "overline" | "line-through" | "no-underline" => Some("text-decoration"),
        "antialiased" | "subpixel-antialiased" => Some("font-smoothing"),
        "truncate" | "text-ellipsis" | "text-clip" => Some("text-overflow"),
        "sr-only" | "not-sr-only" => Some("sr-only"),
        "border" => Some("border-w"),
        "rounded" => Some("rounded"),
        "shadow" => Some("shadow"),
        "ring" => Some("ring-w"),
        "outline-none" | "outline-hidden" => Some("outline"),
        "transition"
        | "transition-all"
        | "transition-colors"
        | "transition-opacity"
        | "transition-shadow"
        | "transition-transform"
        | "transition-none" => Some("transition"),
        "container" => Some("container"),
        _ => None,
    };
    if exact.is_some() {
        return exact;
    }
    // Prefix utilities, longest prefixes first.
    const PREFIXES: &[(&str, &str)] = &[
        ("inset-x-", "inset-x"),
        ("inset-y-", "inset-y"),
        ("inset-", "inset"),
        ("overflow-x-", "overflow-x"),
        ("overflow-y-", "overflow-y"),
        ("overflow-", "overflow"),
        ("gap-x-", "gap-x"),
        ("gap-y-", "gap-y"),
        ("gap-", "gap"),
        ("space-x-", "space-x"),
        ("space-y-", "space-y"),
        ("min-w-", "min-w"),
        ("max-w-", "max-w"),
        ("min-h-", "min-h"),
        ("max-h-", "max-h"),
        ("size-", "size"),
        ("basis-", "basis"),
        ("grid-cols-", "grid-cols"),
        ("grid-rows-", "grid-rows"),
        ("col-span-", "col-span"),
        ("row-span-", "row-span"),
        ("items-", "items"),
        ("justify-", "justify"),
        ("content-", "content"),
        ("self-", "self"),
        ("order-", "order"),
        ("z-", "z"),
        ("top-", "top"),
        ("right-", "right"),
        ("bottom-", "bottom"),
        ("left-", "left"),
        ("px-", "px"),
        ("py-", "py"),
        ("pt-", "pt"),
        ("pr-", "pr"),
        ("pb-", "pb"),
        ("pl-", "pl"),
        ("ps-", "ps"),
        ("pe-", "pe"),
        ("p-", "p"),
        ("mx-", "mx"),
        ("my-", "my"),
        ("mt-", "mt"),
        ("mr-", "mr"),
        ("mb-", "mb"),
        ("ml-", "ml"),
        ("ms-", "ms"),
        ("me-", "me"),
        ("m-", "m"),
        ("w-", "w"),
        ("h-", "h"),
        ("leading-", "leading"),
        ("tracking-", "tracking"),
        ("indent-", "indent"),
        ("align-", "vertical-align"),
        ("whitespace-", "whitespace"),
        ("break-", "word-break"),
        ("list-", "list"),
        ("aspect-", "aspect"),
        ("object-", "object-fit"),
        ("cursor-", "cursor"),
        ("select-", "user-select"),
        ("pointer-events-", "pointer-events"),
        ("opacity-", "opacity"),
        ("duration-", "duration"),
        ("delay-", "delay"),
        ("ease-", "ease"),
        ("scale-x-", "scale-x"),
        ("scale-y-", "scale-y"),
        ("scale-", "scale"),
        ("rotate-", "rotate"),
        ("translate-x-", "translate-x"),
        ("translate-y-", "translate-y"),
        ("skew-x-", "skew-x"),
        ("skew-y-", "skew-y"),
        ("blur-", "blur"),
        ("backdrop-blur-", "backdrop-blur"),
        ("from-", "gradient-from"),
        ("via-", "gradient-via"),
        ("to-", "gradient-to"),
        ("fill-", "fill"),
        ("stroke-", "stroke"),
        ("caret-", "caret"),
        ("accent-", "accent"),
        ("decoration-", "decoration-color"),
        ("outline-", "outline"),
        ("bg-gradient-to-", "bg-gradient"),
        ("bg-linear-to-", "bg-gradient"),
    ];
    for (prefix, group) in PREFIXES {
        if base.starts_with(prefix) {
            return Some(group);
        }
    }
    // Ambiguous families need the value inspected.
    if let Some(value) = base.strip_prefix("text-") {
        return Some(match value {
            "xs" | "sm" | "base" | "lg" | "xl" | "2xl" | "3xl" | "4xl" | "5xl" | "6xl" | "7xl"
            | "8xl" | "9xl" => "font-size",
            "left" | "center" | "right" | "justify" | "start" | "end" => "text-align",
            "wrap" | "nowrap" | "balance" | "pretty" => "text-wrap",
            _ if value.starts_with('[') && is_length(&value[1..]) => "font-size",
            _ => "text-color",
        });
    }
    if let Some(value) = base.strip_prefix("font-") {
        return Some(match value {
            "thin" | "extralight" | "light" | "normal" | "medium" | "semibold" | "bold"
            | "extrabold" | "black" => "font-weight",
            _ => "font-family",
        });
    }
    if let Some(value) = base.strip_prefix("bg-") {
        return Some(match value {
            "fixed" | "local" | "scroll" => "bg-attachment",
            "cover" | "contain" | "auto" => "bg-size",
            "repeat" | "no-repeat" | "repeat-x" | "repeat-y" => "bg-repeat",
            "center" | "top" | "bottom" | "left" | "right" => "bg-position",
            _ => "bg-color",
        });
    }
    if let Some(value) = base.strip_prefix("border-") {
        if let Some(side) = ["x", "y", "t", "r", "b", "l"].iter().find(|side| {
            value == **side
                || value
                    .strip_prefix(**side)
                    .is_some_and(|rest| rest.starts_with('-'))
        }) {
            let rest = value[side.len()..].trim_start_matches('-');
            if rest.is_empty() || rest.chars().all(|ch| ch.is_ascii_digit()) {
                return Some(match *side {
                    "x" => "border-x-w",
                    "y" => "border-y-w",
                    "t" => "border-t-w",
                    "r" => "border-r-w",
                    "b" => "border-b-w",
                    _ => "border-l-w",
                });
            }
        }
        return Some(
            if value.chars().all(|ch| ch.is_ascii_digit()) || value.starts_with('[') {
                "border-w"
            } else if matches!(value, "solid" | "dashed" | "dotted" | "double" | "none") {
                "border-style"
            } else {
                "border-color"
            },
        );
    }
    if let Some(value) = base.strip_prefix("rounded-") {
        for corner in ["tl", "tr", "br", "bl", "t", "r", "b", "l"] {
            if value == corner || value.starts_with(&format!("{corner}-")) {
                return Some(match corner {
                    "tl" => "rounded-tl",
                    "tr" => "rounded-tr",
                    "br" => "rounded-br",
                    "bl" => "rounded-bl",
                    "t" => "rounded-t",
                    "r" => "rounded-r",
                    "b" => "rounded-b",
                    _ => "rounded-l",
                });
            }
        }
        return Some("rounded");
    }
    if let Some(value) = base.strip_prefix("shadow-") {
        return Some(
            if matches!(
                value,
                "xs" | "sm" | "md" | "lg" | "xl" | "2xl" | "inner" | "none"
            ) {
                "shadow"
            } else {
                "shadow-color"
            },
        );
    }
    if let Some(value) = base.strip_prefix("ring-") {
        return Some(
            if value.chars().all(|ch| ch.is_ascii_digit()) || value == "inset" {
                "ring-w"
            } else {
                "ring-color"
            },
        );
    }
    None
}

fn is_length(value: &str) -> bool {
    value.chars().next().is_some_and(|ch| ch.is_ascii_digit())
}
