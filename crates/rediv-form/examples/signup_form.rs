//! A signup form end to end: validation modes, a cross-field rule, a field
//! array, typed parsing and urlencoded round-tripping.
//!
//! Run with `cargo run -p rediv-form --example signup_form`.

use rediv_form::{FieldArray, Form, ValidateMode, Validator};

fn signup_form() -> Form {
    Form::new()
        .validate_mode(ValidateMode::OnBlur)
        .field_with(
            "name",
            "",
            [Validator::required(), Validator::min_length(2)],
        )
        .field_with("email", "", [Validator::required(), Validator::email()])
        .field_with(
            "age",
            "",
            [Validator::required(), Validator::numeric_range(13.0, 120.0)],
        )
        .field_with(
            "password",
            "",
            [Validator::required(), Validator::min_length(8)],
        )
        .field("confirm", "")
        .rule_equals_message("password", "confirm", "Passwords do not match")
        .checkbox("newsletter", false)
        .add_array(
            FieldArray::new("tags", ["rust"])
                .validator(Validator::required())
                .min_rows(1)
                .max_rows(5),
        )
}

fn main() {
    let mut form = signup_form();

    // Submitting empty marks everything touched and reports every problem.
    let errors = form.submit().unwrap_err();
    println!("empty submit, {} fields with errors:", errors.len());
    for (field, messages) in &errors {
        println!("  {field}: {}", messages.join("; "));
    }

    // Fill it in. OnBlur mode: errors refresh when a field loses focus.
    form.set_value("name", "Ada");
    form.blur("name");
    form.set_value("email", "ada@example.com");
    form.set_value("age", "36");
    form.set_value("password", "correct horse");
    form.set_value("confirm", "correct horse");
    form.set_checked("newsletter", true);
    form.get_array_mut("tags").unwrap().push("wasm");

    println!("\ndirty: {}, valid: {}", form.is_dirty(), form.is_valid());
    println!("age as i64: {}", form.get_i64("age").unwrap());

    let submitted = form.submit().expect("filled form is valid");
    println!("submitted email: {}", submitted.get("email").unwrap());
    println!("submitted tags: {:?}", submitted.array("tags").unwrap());
    println!("urlencoded: {}", form.to_urlencoded());

    // The same data arriving as a query string / POST body.
    let mut restored = signup_form();
    let applied = restored
        .apply_urlencoded("name=Ada&email=ada%40example.com&age=36&tags=rust&tags=wasm")
        .unwrap();
    println!(
        "\napplied {applied} keys; newsletter (absent checkbox) = {:?}, tags = {:?}",
        restored.value("newsletter"),
        restored.array_values("tags").unwrap()
    );

    form.reset();
    println!(
        "after reset: dirty = {}, email = {:?}",
        form.is_dirty(),
        form.value("email")
    );
}
