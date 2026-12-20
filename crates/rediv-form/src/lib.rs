//! Form state and validation for Rediv, in pure Rust — no external
//! dependencies, works on every target, with DOM node helpers on wasm32.
//!
//! - **Fields** — [`Field`] carries a string value, its initial value,
//!   touched/dirty state, recorded errors and [`Validator`]s (required,
//!   length, email, URL, numeric range, contains/pattern-lite, one-of and
//!   custom closures).
//! - **Forms** — [`Form`] aggregates named fields and [`FieldArray`]s,
//!   validates on change, blur or submit ([`ValidateMode`]), supports
//!   cross-field rules such as password confirmation, and
//!   [`Form::submit`] returns the values map (plus array rows) or the
//!   errors keyed by field name.
//! - **Typed values** — `value_i64` / `get_f64` / `parse_date` and friends
//!   turn strings into typed values with field errors instead of panics.
//! - **Urlencoded** — serialize a form to
//!   `application/x-www-form-urlencoded` (checkbox and repeated-key
//!   behaviour included) and apply a submission back onto it.
//!
//! ```
//! use rediv_form::{Form, Validator};
//!
//! let mut form = Form::new()
//!     .field_with("email", "", [Validator::required(), Validator::email()])
//!     .checkbox("newsletter", false);
//!
//! // Submitting an untouched form marks everything touched and reports errors.
//! let errors = form.submit().unwrap_err();
//! assert!(errors.contains_key("email"));
//!
//! form.set_value("email", "ada@example.com");
//! form.set_checked("newsletter", true);
//! assert_eq!(form.to_urlencoded(), "email=ada%40example.com&newsletter=true");
//! assert!(form.submit().is_ok());
//! ```
//!
//! On wasm32 with the default `rediv` feature, the `dom` module builds
//! bound input/textarea/select/checkbox nodes with error text and
//! `aria-invalid` / `aria-describedby` wiring. This is a deliberately
//! small subset of what full form libraries do — no async validators, no
//! schema derivation, no nested object paths; see the README.

pub mod array;
pub mod field;
pub mod form;
pub mod parse;
pub mod urlencoded;
pub mod validator;

pub use array::FieldArray;
pub use field::{Field, FieldKind, ValidateMode};
pub use form::{CrossValidator, Form, FormErrors, FormValues, Submitted};
pub use parse::{Date, FieldError, parse_bool, parse_date, parse_f64, parse_i64, parse_u64};
pub use urlencoded::DecodeError;
pub use validator::Validator;

#[cfg(all(feature = "rediv", target_arch = "wasm32"))]
pub mod dom;
