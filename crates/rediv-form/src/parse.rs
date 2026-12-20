//! Typed parsing of field values.
//!
//! Form values are strings; these helpers turn them into typed values and
//! report failures as field errors instead of panics or bare `ParseIntError`s.

use std::fmt;

/// An error attached to a named field, e.g. from typed parsing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldError {
    /// Name of the field the error belongs to.
    pub field: String,
    /// Human-readable message, suitable for showing next to the field.
    pub message: String,
}

impl FieldError {
    pub fn new(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for FieldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

impl std::error::Error for FieldError {}

/// A calendar date parsed from `YYYY-MM-DD` ("date-lite": no time, no
/// timezone, no other formats). Ordering is chronological.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    /// Build a date, rejecting impossible days (including leap-year rules).
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        let date = Self { year, month, day };
        date.is_real().then_some(date)
    }

    fn is_real(&self) -> bool {
        if !(1..=12).contains(&self.month) || self.day == 0 {
            return false;
        }
        let leap = (self.year % 4 == 0 && self.year % 100 != 0) || self.year % 400 == 0;
        let days = match self.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => unreachable!(),
        };
        self.day <= days
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn required(value: &str) -> Result<&str, String> {
    let value = value.trim();
    if value.is_empty() {
        Err("This field is required".to_string())
    } else {
        Ok(value)
    }
}

/// Parse a whole number (`-42`, `+7`, ` 12 `).
pub fn parse_i64(value: &str) -> Result<i64, String> {
    required(value)?
        .parse::<i64>()
        .map_err(|_| "Must be a whole number".to_string())
}

/// Parse a non-negative whole number.
pub fn parse_u64(value: &str) -> Result<u64, String> {
    required(value)?
        .parse::<u64>()
        .map_err(|_| "Must be a whole number of 0 or more".to_string())
}

/// Parse a finite decimal number (`3.14`, `-0.5`, `1e3`). `NaN` and
/// infinities are rejected even though `f64::from_str` accepts them.
pub fn parse_f64(value: &str) -> Result<f64, String> {
    let number = required(value)?
        .parse::<f64>()
        .map_err(|_| "Must be a number".to_string())?;
    if number.is_finite() {
        Ok(number)
    } else {
        Err("Must be a number".to_string())
    }
}

/// Parse a boolean: `true`/`false`, `1`/`0`, `on`/`off`, `yes`/`no`
/// (case-insensitive). `on` is what browsers send for a checked checkbox.
pub fn parse_bool(value: &str) -> Result<bool, String> {
    match required(value)?.to_ascii_lowercase().as_str() {
        "true" | "1" | "on" | "yes" => Ok(true),
        "false" | "0" | "off" | "no" => Ok(false),
        _ => Err("Must be true or false".to_string()),
    }
}

/// Parse a strict `YYYY-MM-DD` date and check it exists on the calendar.
pub fn parse_date(value: &str) -> Result<Date, String> {
    let value = required(value)?;
    let err = || "Enter a date as YYYY-MM-DD".to_string();
    let mut parts = value.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return Err(err());
    };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return Err(err());
    }
    let year: i32 = year.parse().map_err(|_| err())?;
    let month: u32 = month.parse().map_err(|_| err())?;
    let day: u32 = day.parse().map_err(|_| err())?;
    Date::new(year, month, day).ok_or_else(|| "That date does not exist".to_string())
}
