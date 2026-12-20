use rediv_form::{Field, FieldArray, Form, ValidateMode, Validator};

fn signup() -> Form {
    Form::new()
        .field_with("email", "", [Validator::required(), Validator::email()])
        .field_with(
            "password",
            "",
            [Validator::required(), Validator::min_length(8)],
        )
        .field("confirm", "")
        .rule_equals("password", "confirm")
        .checkbox("newsletter", false)
}

#[test]
fn field_state_dirty_touched_reset() {
    let mut field = Field::new("name", "Ada");
    assert!(!field.is_dirty());
    assert!(!field.touched());
    field.set_value("Grace");
    assert!(field.is_dirty());
    assert_eq!(field.initial(), "Ada");
    field.blur();
    assert!(field.touched());
    field.reset();
    assert_eq!(field.value(), "Ada");
    assert!(!field.is_dirty());
    assert!(!field.touched());
    field.reset_to("Grace");
    assert_eq!(field.value(), "Grace");
    assert_eq!(field.initial(), "Grace");
    assert!(!field.is_dirty());
}

#[test]
fn submit_marks_all_touched_and_reports_errors() {
    let mut form = signup();
    assert!(!form.is_touched());
    let errors = form.submit().unwrap_err();
    assert!(form.all_touched());
    assert!(errors.contains_key("email"));
    assert!(errors.contains_key("password"));
    // Confirm equals the (empty) password, so no cross-field complaint.
    assert!(!errors.contains_key("confirm"));
    assert!(!errors.contains_key("newsletter"));
}

#[test]
fn submit_returns_values_map() {
    let mut form = signup();
    form.set_value("email", "ada@example.com");
    form.set_value("password", "correct horse");
    form.set_value("confirm", "correct horse");
    form.set_checked("newsletter", true);
    let submitted = form.submit().unwrap();
    assert_eq!(submitted.get("email"), Some("ada@example.com"));
    assert_eq!(submitted.get("newsletter"), Some("true"));
    assert_eq!(submitted.values.len(), 4);
}

#[test]
fn cross_field_confirm_must_match() {
    let mut form = signup();
    form.set_value("email", "ada@example.com");
    form.set_value("password", "correct horse");
    form.set_value("confirm", "wrong horse");
    assert!(!form.is_valid());
    let errors = form.submit().unwrap_err();
    assert_eq!(errors["confirm"], vec!["Does not match".to_string()]);
    // Fixing the confirmation clears it on revalidation.
    form.set_value("confirm", "correct horse");
    assert!(form.is_valid());
    assert!(form.errors().is_empty());
    assert!(form.submit().is_ok());
}

#[test]
fn cross_validator_closure() {
    let mut form = Form::new()
        .field("start", "10")
        .field("end", "5")
        .cross_validator(|form| {
            let start: i64 = form.value("start").unwrap_or("0").parse().unwrap_or(0);
            let end: i64 = form.value("end").unwrap_or("0").parse().unwrap_or(0);
            if end < start {
                vec![("end".to_string(), "End is before start".to_string())]
            } else {
                Vec::new()
            }
        });
    assert!(!form.is_valid());
    let errors = form.submit().unwrap_err();
    assert_eq!(errors["end"], vec!["End is before start".to_string()]);
    form.set_value("end", "12");
    assert!(form.submit().is_ok());
}

#[test]
fn validate_on_change_records_errors_immediately() {
    let mut form = signup(); // OnChange is the default.
    form.set_value("email", "not-an-email");
    let email = form.get("email").unwrap();
    assert!(email.has_errors());
    // Not touched yet, so the UI would not show them.
    assert!(!email.show_errors());
    form.blur("email");
    assert!(form.get("email").unwrap().show_errors());
}

#[test]
fn validate_on_blur_waits_for_blur() {
    let mut form = Form::new().validate_mode(ValidateMode::OnBlur).field_with(
        "email",
        "",
        [Validator::required(), Validator::email()],
    );
    form.set_value("email", "not-an-email");
    assert!(!form.get("email").unwrap().has_errors());
    // Fresh validity still knows.
    assert!(!form.is_valid());
    form.blur("email");
    assert!(form.get("email").unwrap().has_errors());
}

#[test]
fn validate_on_submit_waits_for_submit() {
    let mut form = Form::new()
        .validate_mode(ValidateMode::OnSubmit)
        .field_with("email", "", [Validator::required(), Validator::email()]);
    form.set_value("email", "not-an-email");
    form.blur("email");
    assert!(!form.get("email").unwrap().has_errors());
    assert!(form.get("email").unwrap().touched());
    assert!(form.submit().is_err());
    assert!(form.get("email").unwrap().has_errors());
}

#[test]
fn field_mode_overrides_form_mode() {
    let mut form = Form::new().validate_mode(ValidateMode::OnSubmit).add_field(
        Field::new("email", "")
            .with_validators([Validator::email()])
            .validate_mode(ValidateMode::OnChange),
    );
    form.set_value("email", "not-an-email");
    assert!(form.get("email").unwrap().has_errors());
}

#[test]
fn manual_errors_block_submit_until_value_changes() {
    let mut form = signup();
    form.set_value("email", "ada@example.com");
    form.set_value("password", "correct horse");
    form.set_value("confirm", "correct horse");
    assert!(form.set_error("email", "Already registered"));
    assert!(!form.is_valid());
    let errors = form.submit().unwrap_err();
    assert_eq!(errors["email"], vec!["Already registered".to_string()]);
    // Editing the field clears the manual error.
    form.set_value("email", "ada2@example.com");
    assert!(form.submit().is_ok());
}

#[test]
fn set_and_clear_errors() {
    let mut form = signup();
    assert!(!form.set_error("nope", "x"));
    assert!(!form.set_value("nope", "x"));
    assert!(!form.blur("nope"));
    form.set_error("email", "Taken");
    assert!(form.get("email").unwrap().has_errors());
    assert!(form.clear_errors("email"));
    assert!(!form.get("email").unwrap().has_errors());
    form.submit().unwrap_err();
    assert!(!form.errors().is_empty());
    form.clear_all_errors();
    assert!(form.errors().is_empty());
}

#[test]
fn aggregate_dirty_touched_valid() {
    let mut form = signup();
    assert!(!form.is_dirty());
    assert!(!form.is_valid()); // required fields are empty
    form.set_value("email", "ada@example.com");
    assert!(form.is_dirty());
    form.reset();
    assert!(!form.is_dirty());
    assert_eq!(form.value("email"), Some(""));
    assert!(!form.is_touched());
}

#[test]
fn reset_with_loads_new_initial_values() {
    let mut form = signup();
    form.set_value("email", "ada@example.com");
    let mut values = form.values();
    values.insert("email".to_string(), "grace@example.com".to_string());
    form.reset_with(&values);
    assert_eq!(form.value("email"), Some("grace@example.com"));
    assert!(!form.is_dirty());
}

#[test]
fn duplicate_name_replaces_field() {
    let form = Form::new().field("a", "1").field("a", "2");
    assert_eq!(form.fields().len(), 1);
    assert_eq!(form.value("a"), Some("2"));
    // A name is a field or an array, never both.
    let mut form = form.array("a", ["x"]);
    assert!(form.get("a").is_none());
    assert!(form.get_array("a").is_some());
    assert!(form.remove_field("a"));
    assert!(!form.has_field("a"));
}

#[test]
fn typed_getters() {
    let mut form = Form::new()
        .field("age", "36")
        .field("score", "9.5")
        .field("admin", "on")
        .field("born", "1815-12-10")
        .field("junk", "abc");
    assert_eq!(form.get_i64("age").unwrap(), 36);
    assert_eq!(form.get_f64("score").unwrap(), 9.5);
    assert!(form.get_bool("admin").unwrap());
    assert_eq!(form.get_date("born").unwrap().year, 1815);
    let err = form.get_i64("junk").unwrap_err();
    assert_eq!(err.field, "junk");
    assert_eq!(
        form.get_i64("missing").unwrap_err().message,
        "Unknown field"
    );
    form.set_value("age", "");
    assert_eq!(
        form.get_i64("age").unwrap_err().message,
        "This field is required"
    );
}

#[test]
fn field_array_rows_and_errors() {
    let mut tags = FieldArray::new("tags", ["rust", ""])
        .validator(Validator::required())
        .min_rows(1)
        .max_rows(3);
    assert_eq!(tags.len(), 2);
    assert!(!tags.is_valid());
    assert!(!tags.validate());
    assert_eq!(
        tags.row_errors(1),
        vec!["This field is required".to_string()]
    );
    assert!(tags.row_errors(0).is_empty());
    tags.set_value(1, "wasm");
    assert!(tags.is_valid());
    assert!(tags.is_dirty());
    tags.reset();
    assert_eq!(tags.values(), vec!["rust".to_string(), "".to_string()]);
    assert!(!tags.is_dirty());
}

#[test]
fn field_array_add_remove_move() {
    let mut tags = FieldArray::new("tags", ["a", "b", "c"]);
    assert_eq!(tags.push("d"), 3);
    assert_eq!(tags.remove(0), Some("a".to_string()));
    assert_eq!(tags.values(), vec!["b", "c", "d"]);
    assert!(tags.move_row(2, 0));
    assert_eq!(tags.values(), vec!["d", "b", "c"]);
    assert!(!tags.move_row(0, 9));
    assert!(tags.swap(0, 2));
    assert_eq!(tags.values(), vec!["c", "b", "d"]);
    assert_eq!(tags.insert(1, "x"), 1);
    assert_eq!(tags.values(), vec!["c", "x", "b", "d"]);
    // Rows are renamed to their position after structural changes.
    assert_eq!(tags.row(1).unwrap().name(), "tags[1]");
    assert_eq!(tags.remove(99), None);
    tags.clear();
    assert!(tags.is_empty());
}

#[test]
fn field_array_row_count_bounds() {
    let mut tags = FieldArray::new("tags", Vec::<String>::new()).min_rows(2);
    assert!(!tags.validate());
    assert_eq!(tags.errors(), ["Add at least 2 entries"]);
    tags.push("a");
    tags.push("b");
    assert!(tags.validate());
    let mut tags = FieldArray::new("tags", ["a", "b", "c"]).max_rows(2);
    assert!(!tags.validate());
    assert_eq!(tags.errors(), ["Add at most 2 entries"]);
}

#[test]
fn form_with_array_submit() {
    let mut form = Form::new()
        .field_with("title", "Post", [Validator::required()])
        .add_array(
            FieldArray::new("tags", ["rust", ""])
                .validator(Validator::required())
                .min_rows(1),
        );
    let errors = form.submit().unwrap_err();
    assert_eq!(
        errors["tags[1]"],
        vec!["This field is required".to_string()]
    );
    assert!(form.set_array_value("tags", 1, "wasm"));
    assert!(!form.set_array_value("tags", 9, "x"));
    assert!(!form.set_array_value("nope", 0, "x"));
    let submitted = form.submit().unwrap();
    assert_eq!(submitted.get("title"), Some("Post"));
    assert_eq!(
        submitted.array("tags").unwrap(),
        ["rust".to_string(), "wasm".to_string()]
    );
    assert!(form.is_dirty());
    form.reset();
    assert!(!form.is_dirty());
    assert_eq!(form.array_values("tags").unwrap(), vec!["rust", ""]);
}
