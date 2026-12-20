use rediv_fetch::Value;

#[test]
fn parses_all_value_kinds() {
    let value = Value::parse(
        r#"{"name":"Michal","age":18,"admin":false,"nick":null,"tags":["rap","rust"],"score":9.5}"#,
    )
    .unwrap();
    assert_eq!(value["name"].as_str(), Some("Michal"));
    assert_eq!(value["age"].as_i64(), Some(18));
    assert_eq!(value["admin"].as_bool(), Some(false));
    assert!(value["nick"].is_null());
    assert_eq!(value["tags"][1].as_str(), Some("rust"));
    assert_eq!(value["score"].as_f64(), Some(9.5));
    assert_eq!(value["missing"], Value::Null);
    assert_eq!(value.get("missing"), None);
}

#[test]
fn parses_numbers() {
    assert_eq!(Value::parse("0").unwrap().as_f64(), Some(0.0));
    assert_eq!(Value::parse("-12").unwrap().as_i64(), Some(-12));
    assert_eq!(Value::parse("3.25").unwrap().as_f64(), Some(3.25));
    assert_eq!(Value::parse("1e3").unwrap().as_f64(), Some(1000.0));
    assert_eq!(Value::parse("-2.5E-2").unwrap().as_f64(), Some(-0.025));
    assert_eq!(Value::parse("1.5").unwrap().as_i64(), None);
}

#[test]
fn parses_string_escapes_and_unicode() {
    let value = Value::parse(r#""a\"b\\c\/d\be\ff\ng\rh\ti""#).unwrap();
    assert_eq!(value.as_str(), Some("a\"b\\c/d\u{08}e\u{0c}f\ng\rh\ti"));
    // \u escape and a surrogate pair (U+1F600).
    let value = Value::parse(r#""\u0041\uD83D\uDE00""#).unwrap();
    assert_eq!(value.as_str(), Some("A\u{1F600}"));
    // Raw UTF-8 passes through.
    let value = Value::parse("\"příliš žluťoučký\"").unwrap();
    assert_eq!(value.as_str(), Some("příliš žluťoučký"));
}

#[test]
fn serializes_and_roundtrips() {
    let value = Value::object([
        ("name", Value::from("Michal \"VJ\"")),
        ("age", Value::from(18)),
        ("ratio", Value::from(0.5)),
        ("tags", Value::array(["a", "b"])),
        ("nothing", Value::Null),
        ("ok", Value::from(true)),
    ]);
    let json = value.to_json();
    assert_eq!(
        json,
        r#"{"name":"Michal \"VJ\"","age":18,"ratio":0.5,"tags":["a","b"],"nothing":null,"ok":true}"#
    );
    assert_eq!(Value::parse(&json).unwrap(), value);
    assert_eq!(Value::from(2.0).to_json(), "2");
    assert_eq!(Value::from(-0.25).to_json(), "-0.25");
    // Non-finite numbers become null, like JSON.stringify.
    assert_eq!(Value::from(f64::NAN).to_json(), "null");
    assert_eq!(Value::from(f64::INFINITY).to_json(), "null");
}

#[test]
fn object_order_and_duplicate_keys() {
    let value = Value::parse(r#"{"b":1,"a":2,"b":3}"#).unwrap();
    let keys: Vec<&str> = value
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, _)| key.as_str())
        .collect();
    assert_eq!(keys, ["b", "a", "b"]);
    // Last duplicate wins, like JSON.parse.
    assert_eq!(value["b"].as_i64(), Some(3));
}

#[test]
fn empty_containers_and_whitespace() {
    assert_eq!(Value::parse(" [] ").unwrap(), Value::Array(vec![]));
    assert_eq!(Value::parse("\n{}\t").unwrap(), Value::Object(vec![]));
    assert_eq!(
        Value::parse("[ 1 , [ 2 ] , { \"x\" : null } ]").unwrap()[1][0].as_i64(),
        Some(2)
    );
}

#[test]
fn errors_carry_positions() {
    let error = Value::parse("{\"a\": }").unwrap_err();
    assert_eq!(error.position, 6);
    assert_eq!(error.line, 1);
    assert_eq!(error.column, 7);

    let error = Value::parse("{\n  \"a\": tru\n}").unwrap_err();
    assert_eq!(error.line, 2);

    // Trailing garbage, leading zeros, bare words, unterminated string,
    // bad escape, control character, unpaired surrogate, deep nesting.
    for input in [
        "{} extra",
        "01",
        "hello",
        "\"unterminated",
        r#""bad \x escape""#,
        "\"raw\tcontrol\"",
        r#""\uD83D alone""#,
        r#""\uDE00""#,
        "[1,]",
        "{\"a\" 1}",
        "1.",
        "1e",
        "-",
        "",
    ] {
        assert!(Value::parse(input).is_err(), "expected error for {input:?}");
    }

    let deep = "[".repeat(500);
    let error = Value::parse(&deep).unwrap_err();
    assert!(error.message.contains("too deeply"), "{}", error.message);
}
