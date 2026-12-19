//! Static tabules about HTML, like codegen not need.

/// Void elements are those that cannot have any contents (i.e. children or text nodes).
pub fn is_void(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

/// Boolean attributes are those that can be set to true or false, and do not require a value.
pub fn is_boolean_attr(attr: &str) -> bool {
    matches!(
        attr,
        "allowfullscreen"
            | "async"
            | "autofocus"
            | "autoplay"
            | "checked"
            | "controls"
            | "default"
            | "defer"
            | "disabled"
            | "formnovalidate"
            | "hidden"
            | "ismap"
            | "itemscope"
            | "loop"
            | "multiple"
            | "muted"
            | "nomodule"
            | "novalidate"
            | "open"
            | "playsinline"
            | "readonly"
            | "required"
            | "reversed"
            | "selected"
    )
}

/// Tags on which the `type` attribute is required.
pub fn supports_bind_value(tag: &str) -> bool {
    matches!(tag, "input" | "textarea" | "select")
}

/// <Foo>, <ui:Foo/> is component <div/> is HTML element
pub fn is_component_path(tag: &str) -> bool {
    tag.contains(':') || tag.chars().next().is_some_and(|c| c.is_uppercase())
}
