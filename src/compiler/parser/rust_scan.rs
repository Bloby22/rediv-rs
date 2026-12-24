//! Scanning helpers for skipping over Rust tokens that may contain `<`, `{`
//! or `}` without meaning markup or a block.

/// If a comment, string, raw string or character literal starts at `at`,
/// return the byte index just past it. An unterminated one runs to the end.
pub fn skip_opaque(source: &str, at: usize) -> Option<usize> {
    let bytes = source.as_bytes();
    let rest = &source[at..];
    if rest.starts_with("//") {
        return Some(rest.find('\n').map_or(source.len(), |i| at + i));
    }
    if rest.starts_with("/*") {
        let mut depth = 0;
        let mut i = at;
        while i < bytes.len() {
            if bytes[i..].starts_with(b"/*") {
                depth += 1;
                i += 2;
            } else if bytes[i..].starts_with(b"*/") {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return Some(i);
                }
            } else {
                i += 1;
            }
        }
        return Some(source.len());
    }
    let inside_word = at > 0 && is_ident(bytes[at - 1]);
    // Raw strings: r"", r#""#, br"", cr"".
    let prefix = match bytes[at] {
        b'r' if !inside_word => Some(1),
        b'b' | b'c' if !inside_word && bytes.get(at + 1) == Some(&b'r') => Some(2),
        _ => None,
    };
    if let Some(prefix) = prefix {
        let hashes = bytes[at + prefix..]
            .iter()
            .take_while(|&&b| b == b'#')
            .count();
        let quote = at + prefix + hashes;
        if bytes.get(quote) == Some(&b'"') {
            let close = format!("\"{}", "#".repeat(hashes));
            return Some(
                source[quote + 1..]
                    .find(&close)
                    .map_or(source.len(), |i| quote + 1 + i + close.len()),
            );
        }
    }
    match bytes[at] {
        b'"' => Some(skip_quoted(bytes, at, b'"')),
        b'\'' => {
            // A character literal closes right after one character or an
            // escape; anything else is a lifetime or a label.
            let next = source[at + 1..].chars().next()?;
            let closes = bytes.get(at + 1 + next.len_utf8()) == Some(&b'\'');
            (next == '\\' || closes).then(|| skip_quoted(bytes, at, b'\''))
        }
        _ => None,
    }
}

fn skip_quoted(bytes: &[u8], at: usize, quote: u8) -> usize {
    let mut i = at + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b if b == quote => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

/// Whether a byte can be part of an identifier. Non-ASCII bytes count, as
/// Rust allows Unicode identifiers.
pub fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}
