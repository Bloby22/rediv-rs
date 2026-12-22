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

/// Raw-text elements: everything up to the matching close tag is text,
/// never markup or Rust expressions. In `.rsx`, `<script>` content is
/// JavaScript (so `<`, `{` and `}` in it must not be parsed), and
/// `<style>` content is CSS.
pub fn is_raw_text_element(tag: &str) -> bool {
    matches!(tag, "script" | "style")
}

/// Byte index where the raw text of `tag` ends: the start of its
/// `</tag` close tag in `source`, searching from `from`. The close tag
/// name must be followed by whitespace, `/` or `>` (as in HTML), so
/// `</scriptx>` inside a script does not end it. `None` when unclosed.
pub fn raw_text_end(source: &str, tag: &str, from: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut i = from;
    while i + 2 + tag.len() <= bytes.len() {
        if bytes[i] == b'<'
            && bytes[i + 1] == b'/'
            && source[i + 2..i + 2 + tag.len()].eq_ignore_ascii_case(tag)
        {
            match bytes.get(i + 2 + tag.len()) {
                Some(b'>' | b'/' | b' ' | b'\t' | b'\n' | b'\r') => return Some(i),
                None => return Some(i),
                _ => {}
            }
        }
        i += 1;
    }
    None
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
