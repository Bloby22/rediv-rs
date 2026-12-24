//! Small pure helpers that are useful in components on every target.
//!
//! Nothing here touches the DOM, so these functions work the same in
//! native tests, on wasm32 and on the desktop. They cover the little
//! string jobs components keep repeating: conditional class names,
//! URL slugs, HTML escaping, shortening text and picking the right
//! word form for a count.

/// Join class names, keeping only the ones whose condition holds.
///
/// Each entry is `(enabled, class)`. Disabled entries and empty or
/// whitespace-only class strings are dropped, and the rest are joined
/// with single spaces, so the result can go straight into a `class`
/// attribute without stray gaps.
///
/// ```
/// use rediv::util::classes;
///
/// let active = true;
/// assert_eq!(
///     classes([(true, "btn"), (active, "btn-active"), (false, "hidden")]),
///     "btn btn-active"
/// );
/// ```
pub fn classes<'a>(entries: impl IntoIterator<Item = (bool, &'a str)>) -> String {
    entries
        .into_iter()
        .filter(|(enabled, _)| *enabled)
        .map(|(_, class)| class.trim())
        .filter(|class| !class.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Turn a title into a lowercase URL slug.
///
/// ASCII letters and digits are kept, every run of other characters
/// becomes a single `-`, and leading or trailing dashes are removed.
/// Accented Latin letters are transliterated to ASCII, so
/// `"Krásná neděle"` becomes `"krasna-nedele"`, whether the accents
/// are precomposed or combining marks. Other scripts, such as
/// Cyrillic or Greek, act as separators.
///
/// ```
/// use rediv::util::slugify;
///
/// assert_eq!(slugify("Hello, Rediv World!"), "hello-rediv-world");
/// assert_eq!(slugify("  --Already--slugged--  "), "already-slugged");
/// assert_eq!(slugify("Žluťoučký kůň"), "zlutoucky-kun");
/// ```
pub fn slugify(title: &str) -> String {
    let mut slug = String::with_capacity(title.len());
    let mut pending_dash = false;
    for character in title.chars() {
        // Combining accents belong to the letter before them.
        if matches!(character, '\u{0300}'..='\u{036f}') {
            continue;
        }
        let mut buffer = [0; 4];
        let ascii = if character.is_ascii_alphanumeric() {
            &*character.encode_utf8(&mut buffer)
        } else if let Some(replacement) = transliterate(character) {
            replacement
        } else {
            pending_dash = true;
            continue;
        };
        if pending_dash && !slug.is_empty() {
            slug.push('-');
        }
        pending_dash = false;
        slug.extend(ascii.chars().map(|c| c.to_ascii_lowercase()));
    }
    slug
}

/// The ASCII spelling of an accented or special Latin letter.
fn transliterate(character: char) -> Option<&'static str> {
    Some(match character {
        'à' | 'À' | 'á' | 'Á' | 'â' | 'Â' | 'ã' | 'Ã' | 'ä' | 'Ä' | 'å' | 'Å' | 'ā' | 'Ā' | 'ă'
        | 'Ă' | 'ą' | 'Ą' => "a",
        'ç' | 'Ç' | 'ć' | 'Ć' | 'ĉ' | 'Ĉ' | 'ċ' | 'Ċ' | 'č' | 'Č' => "c",
        'ď' | 'Ď' | 'đ' | 'Đ' | 'ð' | 'Ð' => "d",
        'è' | 'È' | 'é' | 'É' | 'ê' | 'Ê' | 'ë' | 'Ë' | 'ē' | 'Ē' | 'ĕ' | 'Ĕ' | 'ė' | 'Ė' | 'ę'
        | 'Ę' | 'ě' | 'Ě' => "e",
        'ĝ' | 'Ĝ' | 'ğ' | 'Ğ' | 'ġ' | 'Ġ' | 'ģ' | 'Ģ' => "g",
        'ĥ' | 'Ĥ' | 'ħ' | 'Ħ' => "h",
        'ì' | 'Ì' | 'í' | 'Í' | 'î' | 'Î' | 'ï' | 'Ï' | 'ĩ' | 'Ĩ' | 'ī' | 'Ī' | 'ĭ' | 'Ĭ' | 'į'
        | 'Į' | 'ı' => "i",
        'ĵ' | 'Ĵ' => "j",
        'ķ' | 'Ķ' => "k",
        'ĺ' | 'Ĺ' | 'ļ' | 'Ļ' | 'ľ' | 'Ľ' | 'ŀ' | 'Ŀ' | 'ł' | 'Ł' => "l",
        'ñ' | 'Ñ' | 'ń' | 'Ń' | 'ņ' | 'Ņ' | 'ň' | 'Ň' | 'ŋ' | 'Ŋ' => "n",
        'ò' | 'Ò' | 'ó' | 'Ó' | 'ô' | 'Ô' | 'õ' | 'Õ' | 'ö' | 'Ö' | 'ø' | 'Ø' | 'ō' | 'Ō' | 'ŏ'
        | 'Ŏ' | 'ő' | 'Ő' => "o",
        'ŕ' | 'Ŕ' | 'ŗ' | 'Ŗ' | 'ř' | 'Ř' => "r",
        'ś' | 'Ś' | 'ŝ' | 'Ŝ' | 'ş' | 'Ş' | 'š' | 'Š' | 'ș' | 'Ș' => "s",
        'ţ' | 'Ţ' | 'ť' | 'Ť' | 'ŧ' | 'Ŧ' | 'ț' | 'Ț' => "t",
        'ù' | 'Ù' | 'ú' | 'Ú' | 'û' | 'Û' | 'ü' | 'Ü' | 'ũ' | 'Ũ' | 'ū' | 'Ū' | 'ŭ' | 'Ŭ' | 'ů'
        | 'Ů' | 'ű' | 'Ű' | 'ų' | 'Ų' => "u",
        'ŵ' | 'Ŵ' => "w",
        'ý' | 'Ý' | 'ÿ' | 'Ÿ' | 'ŷ' | 'Ŷ' => "y",
        'ź' | 'Ź' | 'ż' | 'Ż' | 'ž' | 'Ž' => "z",
        'İ' => "i",
        'æ' | 'Æ' => "ae",
        'œ' | 'Œ' => "oe",
        'ß' | 'ẞ' => "ss",
        'þ' | 'Þ' => "th",
        _ => return None,
    })
}

/// Escape the characters that are special in HTML text and attributes.
///
/// `&`, `<`, `>`, `"` and `'` become entities, so user-supplied text
/// can be interpolated into markup or an attribute value safely.
///
/// ```
/// use rediv::util::escape_html;
///
/// assert_eq!(escape_html("<b>\"Tom & Jerry\"</b>"),
///            "&lt;b&gt;&quot;Tom &amp; Jerry&quot;&lt;/b&gt;");
/// ```
pub fn escape_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

/// Shorten text to at most `max_chars` characters, ending with `…`.
///
/// Counting is by Unicode scalar values, not bytes, so multi-byte
/// characters are never split. Text that already fits is returned
/// unchanged; the ellipsis counts toward the limit, and a limit of
/// zero returns an empty string.
///
/// ```
/// use rediv::util::truncate_chars;
///
/// assert_eq!(truncate_chars("krásná neděle", 6), "krásn…");
/// assert_eq!(truncate_chars("short", 10), "short");
/// ```
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    let kept: String = text.chars().take(max_chars - 1).collect();
    format!("{kept}…")
}

/// Pick the singular or plural word form for a count.
///
/// Returns `singular` when `count` is exactly 1 and `plural`
/// otherwise, which matches English and is handy for labels such as
/// `"1 item"` versus `"5 items"`.
///
/// ```
/// use rediv::util::pluralize;
///
/// assert_eq!(pluralize(1, "item", "items"), "item");
/// assert_eq!(pluralize(0, "item", "items"), "items");
/// ```
pub fn pluralize<'a>(count: usize, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 { singular } else { plural }
}

/// Clamp a number into the inclusive range `min..=max`.
///
/// Works for any ordered type. If `min` is greater than `max`, the
/// bounds are swapped first, so the result is always inside the
/// interval between them.
///
/// ```
/// use rediv::util::clamp;
///
/// assert_eq!(clamp(12, 0, 10), 10);
/// assert_eq!(clamp(-3, 0, 10), 0);
/// assert_eq!(clamp(5, 10, 0), 5);
/// ```
pub fn clamp<T: Ord>(value: T, min: T, max: T) -> T {
    let (low, high) = if min <= max { (min, max) } else { (max, min) };
    value.clamp(low, high)
}
