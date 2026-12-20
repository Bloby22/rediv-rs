use rediv_form::urlencoded::{self, DecodeError};
use rediv_form::{Date, FieldArray, Form, Validator, parse_bool, parse_date, parse_f64, parse_i64};

#[test]
fn encode_component() {
    assert_eq!(urlencoded::encode_component("Ada Lovelace"), "Ada+Lovelace");
    assert_eq!(urlencoded::encode_component("a+b&c=d"), "a%2Bb%26c%3Dd");
    assert_eq!(urlencoded::encode_component("~ok-_.x"), "~ok-_.x");
    // UTF-8 bytes are percent-encoded individually.
    assert_eq!(urlencoded::encode_component("č"), "%C4%8D");
}

#[test]
fn decode_component() {
    assert_eq!(
        urlencoded::decode_component("Ada+Lovelace").unwrap(),
        "Ada Lovelace"
    );
    assert_eq!(urlencoded::decode_component("%C4%8D").unwrap(), "č");
    assert_eq!(urlencoded::decode_component("%2f").unwrap(), "/");
    assert!(matches!(
        urlencoded::decode_component("%zz"),
        Err(DecodeError::InvalidPercentEncoding(_))
    ));
    assert!(matches!(
        urlencoded::decode_component("abc%"),
        Err(DecodeError::InvalidPercentEncoding(_))
    ));
    assert!(matches!(
        urlencoded::decode_component("%FF"),
        Err(DecodeError::InvalidUtf8(_))
    ));
}

#[test]
fn parse_keeps_repeated_keys_in_order() {
    let pairs = urlencoded::parse("tag=rust&tag=wasm&empty=&flag&&x=1").unwrap();
    assert_eq!(
        pairs,
        vec![
            ("tag".to_string(), "rust".to_string()),
            ("tag".to_string(), "wasm".to_string()),
            ("empty".to_string(), "".to_string()),
            ("flag".to_string(), "".to_string()),
            ("x".to_string(), "1".to_string()),
        ]
    );
    assert_eq!(urlencoded::parse("").unwrap().len(), 0);
}

#[test]
fn parse_map_last_wins_and_multi_groups() {
    let map = urlencoded::parse_map("a=1&a=2&b=3").unwrap();
    assert_eq!(map["a"], "2");
    let multi = urlencoded::parse_multi("a=1&a=2&b=3").unwrap();
    assert_eq!(multi["a"], vec!["1", "2"]);
    assert_eq!(multi["b"], vec!["3"]);
}

#[test]
fn serialize_round_trip() {
    let pairs = [("name", "Ada Lovelace"), ("tag", "č"), ("tag", "wasm")];
    let encoded = urlencoded::serialize(pairs);
    assert_eq!(encoded, "name=Ada+Lovelace&tag=%C4%8D&tag=wasm");
    let parsed = urlencoded::parse(&encoded).unwrap();
    assert_eq!(parsed.len(), 3);
    assert_eq!(parsed[1].1, "č");
}

#[test]
fn form_to_urlencoded_checkbox_and_array() {
    let mut form = Form::new()
        .field("email", "ada@example.com")
        .checkbox("newsletter", false)
        .checkbox("terms", true)
        .add_array(FieldArray::new("tags", ["rust", "wasm"]));
    // Unchecked checkbox omitted, checked one present, array key repeated.
    assert_eq!(
        form.to_urlencoded(),
        "email=ada%40example.com&terms=true&tags=rust&tags=wasm"
    );
    form.set_checked("newsletter", true);
    assert!(form.to_urlencoded().contains("newsletter=true"));
}

#[test]
fn form_apply_urlencoded() {
    let mut form = Form::new()
        .field_with("email", "", [Validator::email()])
        .checkbox("newsletter", true)
        .add_array(FieldArray::new("tags", ["old"]));
    let applied = form
        .apply_urlencoded("email=ada%40example.com&tags=rust&tags=wasm&unknown=1")
        .unwrap();
    assert_eq!(applied, 3);
    assert_eq!(form.value("email"), Some("ada@example.com"));
    assert_eq!(form.array_values("tags").unwrap(), vec!["rust", "wasm"]);
    // Absent checkbox becomes unchecked; absent text fields keep values.
    assert_eq!(form.value("newsletter"), Some("false"));
    // `[]` suffix is accepted for arrays, `on` for checkboxes.
    form.apply_urlencoded("tags[]=go&newsletter=on").unwrap();
    assert_eq!(form.array_values("tags").unwrap(), vec!["go"]);
    assert_eq!(form.value("newsletter"), Some("true"));
    // Repeated scalar key: last wins.
    form.apply_urlencoded("email=a%40b.co&email=c%40d.co")
        .unwrap();
    assert_eq!(form.value("email"), Some("c@d.co"));
    assert!(form.apply_urlencoded("email=%zz").is_err());
}

#[test]
fn typed_parsing() {
    assert_eq!(parse_i64(" -42 ").unwrap(), -42);
    assert!(parse_i64("4.2").is_err());
    assert!(parse_i64("").is_err());
    assert_eq!(parse_f64("1e3").unwrap(), 1000.0);
    assert!(parse_f64("NaN").is_err());
    assert!(parse_f64("inf").is_err());
    for (input, expected) in [
        ("true", true),
        ("TRUE", true),
        ("on", true),
        ("1", true),
        ("yes", true),
        ("false", false),
        ("off", false),
        ("0", false),
        ("no", false),
    ] {
        assert_eq!(parse_bool(input).unwrap(), expected, "{input}");
    }
    assert!(parse_bool("maybe").is_err());
}

#[test]
fn date_lite() {
    let date = parse_date("2024-02-29").unwrap(); // leap year
    assert_eq!(date, Date::new(2024, 2, 29).unwrap());
    assert_eq!(date.to_string(), "2024-02-29");
    assert!(parse_date("2023-02-29").is_err()); // not a leap year
    assert!(parse_date("2024-13-01").is_err());
    assert!(parse_date("2024-00-10").is_err());
    assert!(parse_date("2024-1-1").is_err()); // strict widths
    assert!(parse_date("10.12.1815").is_err());
    assert!(parse_date("2024-02-30").is_err());
    assert!(parse_date("2024-01-01").unwrap() < parse_date("2024-01-02").unwrap());
}
