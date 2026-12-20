use rediv_form::Validator;

#[test]
fn required_rejects_empty_and_whitespace() {
    let v = Validator::required();
    assert!(v.validate("").is_some());
    assert!(v.validate("   ").is_some());
    assert!(v.validate(" x ").is_none());
    assert!(v.is_required());
}

#[test]
fn optional_validators_pass_on_empty() {
    for v in [
        Validator::min_length(3),
        Validator::max_length(1),
        Validator::email(),
        Validator::url(),
        Validator::numeric_range(0.0, 1.0),
        Validator::contains("x"),
        Validator::pattern_lite("x*"),
        Validator::one_of(["a"]),
    ] {
        assert!(v.validate("").is_none(), "{v:?} should pass on empty");
        assert!(v.validate("  ").is_none(), "{v:?} should pass on blank");
    }
}

#[test]
fn length_counts_characters_not_bytes() {
    assert!(Validator::min_length(3).validate("ab").is_some());
    assert!(Validator::min_length(3).validate("abc").is_none());
    // 'č' is two bytes in UTF-8 but one character.
    assert!(Validator::max_length(2).validate("čč").is_none());
    assert!(Validator::max_length(2).validate("ččč").is_some());
}

#[test]
fn email_shape() {
    let v = Validator::email();
    for good in ["a@example.com", "first.last+tag@sub.domain.co.uk", "a@b.io"] {
        assert!(v.validate(good).is_none(), "{good}");
    }
    for bad in [
        "plain",
        "a@b",
        "a@.com",
        "@example.com",
        "a b@example.com",
        "a@example",
        "a@@example.com",
        ".a@example.com",
        "a@example.c",
        "a@-example.com",
    ] {
        assert!(v.validate(bad).is_some(), "{bad}");
    }
}

#[test]
fn url_shape() {
    let v = Validator::url();
    for good in [
        "https://example.com",
        "http://sub.example.com/path?q=1#frag",
        "https://example.com:8443/x",
        "http://localhost:3000/dev",
    ] {
        assert!(v.validate(good).is_none(), "{good}");
    }
    for bad in [
        "example.com",
        "ftp://example.com",
        "https://example",
        "https://exa mple.com",
        "https://example.com:port",
        "https://",
    ] {
        assert!(v.validate(bad).is_some(), "{bad}");
    }
}

#[test]
fn numeric_range() {
    let v = Validator::numeric_range(13.0, 120.0);
    assert!(v.validate("13").is_none());
    assert!(v.validate("120").is_none());
    assert!(v.validate("36.5").is_none());
    assert!(v.validate("12").is_some());
    assert!(v.validate("121").is_some());
    assert_eq!(v.validate("abc").unwrap(), "Must be a number");
    assert!(v.validate("NaN").is_some());
    assert!(v.validate("inf").is_some());
    // Swapped bounds are normalised.
    assert!(Validator::numeric_range(10.0, 0.0).validate("5").is_none());
}

#[test]
fn contains_starts_ends() {
    assert!(Validator::contains("ell").validate("hello").is_none());
    assert!(Validator::contains("z").validate("hello").is_some());
    assert!(Validator::starts_with("he").validate("hello").is_none());
    assert!(Validator::starts_with("lo").validate("hello").is_some());
    assert!(Validator::ends_with("lo").validate("hello").is_none());
    assert!(Validator::ends_with("he").validate("hello").is_some());
}

#[test]
fn pattern_lite_glob() {
    let v = Validator::pattern_lite("*-*@*.*");
    assert!(v.validate("a-b@c.d").is_none());
    assert!(v.validate("ab@c.d").is_some());
    let v = Validator::pattern_lite("??-??");
    assert!(v.validate("ab-cd").is_none());
    assert!(v.validate("a-cd").is_some());
    assert!(v.validate("abc-de").is_some());
    // `*` backtracking.
    let v = Validator::pattern_lite("*a*b*");
    assert!(v.validate("xxaybzz").is_none());
    assert!(v.validate("ba").is_some());
    // Whole-string match, not substring.
    assert!(Validator::pattern_lite("abc").validate("xabcx").is_some());
}

#[test]
fn one_of() {
    let v = Validator::one_of(["red", "green"]);
    assert!(v.validate("red").is_none());
    assert!(v.validate("blue").is_some());
}

#[test]
fn custom_runs_on_empty_too() {
    let v = Validator::custom(|value| {
        if value == "forbidden" || value.is_empty() {
            Some("nope".to_string())
        } else {
            None
        }
    });
    assert_eq!(v.validate("").unwrap(), "nope");
    assert_eq!(v.validate("forbidden").unwrap(), "nope");
    assert!(v.validate("fine").is_none());
}

#[test]
fn custom_message_overrides_default() {
    let v = Validator::required().message("We need this");
    assert_eq!(v.validate("").unwrap(), "We need this");
    let v = Validator::min_length(5).message("Too short");
    assert_eq!(v.validate("ab").unwrap(), "Too short");
    assert!(v.validate("abcde").is_none());
}
