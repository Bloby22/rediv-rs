# rediv-form

Form state and validation for [Rediv](../../README.md), in pure Rust — no
external dependencies, no schema language, works on every target. On
wasm32 it also builds bound DOM nodes through the Rediv runtime.

```rust
use rediv_form::{Form, Validator};

let mut form = Form::new()
    .field_with("email", "", [Validator::required(), Validator::email()])
    .field_with("password", "", [Validator::required(), Validator::min_length(8)])
    .field("confirm", "")
    .rule_equals("password", "confirm")
    .checkbox("newsletter", false);

form.set_value("email", "ada@example.com");
form.set_value("password", "correct horse");
form.set_value("confirm", "correct horse");

let submitted = form.submit().expect("valid form");
assert_eq!(submitted.get("email"), Some("ada@example.com"));
assert_eq!(form.to_urlencoded(),
           "email=ada%40example.com&password=correct+horse&confirm=correct+horse");
```

## Fields and validators

Every field is string-valued and carries its initial value, `touched` /
`is_dirty()` state and recorded errors. Validators: `required`,
`min_length` / `max_length` (characters, not bytes), `email` and `url`
(shape checks, not full RFC validation), `numeric_range`, `contains` /
`starts_with` / `ends_with`, `pattern_lite` (glob: `*` any run, `?` one
character, whole-string match), `one_of`, and `custom` closures. Any
validator takes a custom message via `.message("…")`.

Like HTML, every built-in except `required` passes on an empty value, so
optional fields stay quiet until filled. Custom closures always run.

Validation timing is a `ValidateMode` per form (fields and arrays may
override): `OnChange` (default), `OnBlur`, or `OnSubmit`. `submit()`
always marks everything touched, validates everything, and returns the
values map plus array rows, or errors keyed by field name. Cross-field
rules are closures over the whole form (`cross_validator`), with
`rule_equals` built in for password confirmation. Manual errors
(`set_error`, e.g. "already taken" from a server) block submission until
the value changes or they are cleared. `reset()` restores initial values;
`reset_with()` loads a record as the new initial state.

## Field arrays

`FieldArray` is a repeatable list of rows, each a full field with its own
errors, plus `min_rows` / `max_rows`. Rows can be pushed, inserted,
removed, moved and swapped; row errors are keyed `tags[1]` in submit
errors, and rows serialize as repeated urlencoded keys.

## Typed values and urlencoded data

`form.get_i64("age")`, `field.value_date()`, `parse_bool` and friends
return typed values or a `FieldError` — including a strict `YYYY-MM-DD`
date check with real calendar rules (no time or timezone handling).

`to_urlencoded()` serializes like a browser: unchecked checkboxes are
omitted, array rows repeat their key, spaces become `+`.
`apply_urlencoded()` does the reverse for a query string or POST body:
unknown keys are ignored, repeated scalar keys take the last value,
`tags[]` is accepted for arrays, and a checkbox missing from the
submission becomes unchecked.

## DOM helpers (wasm32)

With the default `rediv` feature, `rediv_form::dom` builds nodes bound to
a shared form (`Rc<RefCell<Form>>`):

```rust
use rediv_form::dom;

let form = dom::shared(signup_form());
let node = dom::submit_form(&form, |result| { /* values or errors */ })
    .child(dom::label("email", "Email"))
    .child(dom::email_input(&form, "email"))
    .child(dom::error_text(&form, "email"))
    .child(dom::checkbox(&form, "newsletter"))
    .build();
```

`input` / `text_input` / `email_input` / `password_input`, `textarea`,
`select` and `checkbox` wire `bind_value` / `bind_checked` plus blur
tracking, and set `name`, `id`, `required`, `aria-invalid` and
`aria-describedby` (pointing at the `error_text` node's id) while an
error is shown. `submit_form` prevents the browser submit and routes it
through `Form::submit`. Helpers snapshot value and errors at build time —
re-render after state changes to reflect them, as elsewhere in Rediv.

## What this is not

A deliberately small subset of full form libraries: values are strings
(typed access is by parsing, there is no derive/schema), validators are
synchronous only, there are no nested object paths (`address.city` is
just a field name), no async/server round-trips, and email/URL checks are
shape checks. Disable default features for server-side validation only.

## Example

```sh
cargo run -p rediv-form --example signup_form
```

walks a signup form through a failed submit, filling, typed parsing,
urlencoded round-tripping and reset.

## License

MIT OR Apache-2.0, like the rest of Rediv.
