//! Single-field validators.
//!
//! A [`Validator`] checks one string value and yields an error message when
//! the value is unacceptable. Following HTML form behaviour, every built-in
//! validator except [`Validator::required`] treats an empty (or
//! whitespace-only) value as valid, so optional fields pass until the user
//! types something. Add `required` when a value must be present. Custom
//! closures always run, including on empty values, so they keep full
//! control.

use std::sync::Arc;

type CustomValidator = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

#[derive(Clone)]
enum Kind {
    Required,
    MinLength(usize),
    MaxLength(usize),
    Email,
    Url,
    NumericRange(f64, f64),
    Contains(String),
    StartsWith(String),
    EndsWith(String),
    PatternLite(String),
    OneOf(Vec<String>),
    Custom(CustomValidator),
}

/// One validation rule for a string field.
///
/// Build rules with the associated functions and attach them to a field:
///
/// ```
/// use rediv_form::Validator;
///
/// let email = Validator::email();
/// assert!(email.validate("a@example.com").is_none());
/// assert!(email.validate("nope").is_some());
/// // Optional by default: empty passes everything except `required`.
/// assert!(email.validate("").is_none());
/// assert!(Validator::required().validate("  ").is_some());
/// ```
#[derive(Clone)]
pub struct Validator {
    kind: Kind,
    message: Option<String>,
}

impl Validator {
    fn new(kind: Kind) -> Self {
        Self {
            kind,
            message: None,
        }
    }

    /// Override the default error message.
    pub fn message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// The value must be present: non-empty after trimming whitespace.
    pub fn required() -> Self {
        Self::new(Kind::Required)
    }

    /// At least `min` characters (counted as Unicode scalar values).
    pub fn min_length(min: usize) -> Self {
        Self::new(Kind::MinLength(min))
    }

    /// At most `max` characters (counted as Unicode scalar values).
    pub fn max_length(max: usize) -> Self {
        Self::new(Kind::MaxLength(max))
    }

    /// A plausible email address: one `@`, a non-empty local part without
    /// spaces, and a domain with a dot and a final label of 2+ characters.
    /// This is a shape check, not full RFC 5322 validation.
    pub fn email() -> Self {
        Self::new(Kind::Email)
    }

    /// An `http://` or `https://` URL whose host contains a dot (or is
    /// `localhost`), with an optional port and path. Shape check only.
    pub fn url() -> Self {
        Self::new(Kind::Url)
    }

    /// The value parses as a finite number between `min` and `max`
    /// (inclusive). Bounds are swapped if given in the wrong order.
    pub fn numeric_range(min: f64, max: f64) -> Self {
        let (min, max) = if min <= max { (min, max) } else { (max, min) };
        Self::new(Kind::NumericRange(min, max))
    }

    /// The value contains `needle` as a substring.
    pub fn contains(needle: impl Into<String>) -> Self {
        Self::new(Kind::Contains(needle.into()))
    }

    /// The value starts with `prefix`.
    pub fn starts_with(prefix: impl Into<String>) -> Self {
        Self::new(Kind::StartsWith(prefix.into()))
    }

    /// The value ends with `suffix`.
    pub fn ends_with(suffix: impl Into<String>) -> Self {
        Self::new(Kind::EndsWith(suffix.into()))
    }

    /// Glob-lite pattern matched against the whole value: `*` matches any
    /// run of characters (including none), `?` matches exactly one
    /// character, everything else is literal. There is no escaping and no
    /// character classes — reach for [`Validator::custom`] beyond that.
    pub fn pattern_lite(pattern: impl Into<String>) -> Self {
        Self::new(Kind::PatternLite(pattern.into()))
    }

    /// The value is exactly one of `options` (for selects and radio groups).
    pub fn one_of<I, S>(options: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::new(Kind::OneOf(options.into_iter().map(Into::into).collect()))
    }

    /// A custom rule. Return `Some(message)` to fail, `None` to pass.
    /// Unlike the built-ins, the closure also runs on empty values.
    pub fn custom<F>(check: F) -> Self
    where
        F: Fn(&str) -> Option<String> + Send + Sync + 'static,
    {
        Self::new(Kind::Custom(Arc::new(check)))
    }

    /// Whether this is the [`Validator::required`] rule.
    pub fn is_required(&self) -> bool {
        matches!(self.kind, Kind::Required)
    }

    /// Check `value`; `Some(message)` means invalid.
    pub fn validate(&self, value: &str) -> Option<String> {
        let default = self.check(value)?;
        Some(self.message.clone().unwrap_or(default))
    }

    fn check(&self, value: &str) -> Option<String> {
        let empty = value.trim().is_empty();
        match &self.kind {
            Kind::Required => empty.then(|| "This field is required".to_string()),
            Kind::Custom(check) => check(value),
            _ if empty => None,
            Kind::MinLength(min) => {
                (value.chars().count() < *min).then(|| format!("Must be at least {min} characters"))
            }
            Kind::MaxLength(max) => {
                (value.chars().count() > *max).then(|| format!("Must be at most {max} characters"))
            }
            Kind::Email => (!is_email(value)).then(|| "Enter a valid email address".to_string()),
            Kind::Url => (!is_url(value)).then(|| "Enter a valid URL".to_string()),
            Kind::NumericRange(min, max) => match value.trim().parse::<f64>() {
                Ok(number) if number.is_finite() && number >= *min && number <= *max => None,
                Ok(number) if number.is_finite() => Some(format!(
                    "Must be between {} and {}",
                    fmt_num(*min),
                    fmt_num(*max)
                )),
                _ => Some("Must be a number".to_string()),
            },
            Kind::Contains(needle) => {
                (!value.contains(needle.as_str())).then(|| format!("Must contain {needle:?}"))
            }
            Kind::StartsWith(prefix) => {
                (!value.starts_with(prefix.as_str())).then(|| format!("Must start with {prefix:?}"))
            }
            Kind::EndsWith(suffix) => {
                (!value.ends_with(suffix.as_str())).then(|| format!("Must end with {suffix:?}"))
            }
            Kind::PatternLite(pattern) => (!glob_match(pattern, value))
                .then(|| "Does not match the expected format".to_string()),
            Kind::OneOf(options) => (!options.iter().any(|option| option == value))
                .then(|| format!("Must be one of: {}", options.join(", "))),
        }
    }
}

impl std::fmt::Debug for Validator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match &self.kind {
            Kind::Required => "required",
            Kind::MinLength(_) => "min_length",
            Kind::MaxLength(_) => "max_length",
            Kind::Email => "email",
            Kind::Url => "url",
            Kind::NumericRange(..) => "numeric_range",
            Kind::Contains(_) => "contains",
            Kind::StartsWith(_) => "starts_with",
            Kind::EndsWith(_) => "ends_with",
            Kind::PatternLite(_) => "pattern_lite",
            Kind::OneOf(_) => "one_of",
            Kind::Custom(_) => "custom",
        };
        f.debug_struct("Validator")
            .field("kind", &name)
            .field("message", &self.message)
            .finish()
    }
}

fn fmt_num(number: f64) -> String {
    if number.fract() == 0.0 && number.abs() < 1e15 {
        format!("{}", number as i64)
    } else {
        format!("{number}")
    }
}

fn is_email(value: &str) -> bool {
    let value = value.trim();
    if value.chars().any(char::is_whitespace) {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else {
        return false;
    };
    if local.is_empty()
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || domain.contains('@')
    {
        return false;
    }
    is_host(domain) && domain.contains('.')
}

/// Host shape shared by email domains and URL hosts: dot-separated labels of
/// letters, digits and inner hyphens; the final label needs 2+ characters
/// when a dot is present.
fn is_host(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let labels: Vec<&str> = host.split('.').collect();
    for (index, label) in labels.iter().enumerate() {
        if label.is_empty()
            || label.starts_with('-')
            || label.ends_with('-')
            || !label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        {
            return false;
        }
        if index == labels.len() - 1 && labels.len() > 1 && label.len() < 2 {
            return false;
        }
    }
    true
}

fn is_url(value: &str) -> bool {
    let value = value.trim();
    if value.chars().any(char::is_whitespace) {
        return false;
    }
    let Some(rest) = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
    else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    // Strip optional userinfo.
    let authority = authority.rsplit('@').next().unwrap_or("");
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    if let Some(port) = port {
        if port.is_empty() || !port.chars().all(|c| c.is_ascii_digit()) {
            return false;
        }
    }
    host == "localhost" || (host.contains('.') && is_host(host))
}

/// Whole-string glob match: `*` any run, `?` exactly one character.
fn glob_match(pattern: &str, value: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let value: Vec<char> = value.chars().collect();
    // Classic two-pointer match with backtracking to the last `*`.
    let (mut p, mut v) = (0usize, 0usize);
    let (mut star, mut star_value) = (None::<usize>, 0usize);
    while v < value.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == value[v]) {
            p += 1;
            v += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            star_value = v;
            p += 1;
        } else if let Some(star_at) = star {
            p = star_at + 1;
            star_value += 1;
            v = star_value;
        } else {
            return false;
        }
    }
    while p < pattern.len() && pattern[p] == '*' {
        p += 1;
    }
    p == pattern.len()
}
