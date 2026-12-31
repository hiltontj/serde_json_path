//! Regression tests for reported issues

use serde_json::json;
use serde_json_path::JsonPath;
#[cfg(feature = "trace")]
use test_log::test;

// This test is meant for issue #49, which can be found here:
// https://github.com/hiltontj/serde_json_path/issues/49
#[test]
fn issue_49() {
    let value = json!({"a": 1, "b": 2});
    let path = JsonPath::parse("$[?(@.a == 2)]").expect("parses JSONPath");
    assert!(path.query(&value).is_empty());
}

// This test is meant for issue #60, which can be found here:
// https://github.com/hiltontj/serde_json_path/issues/60
#[test]
fn issue_60() {
    let value = json!([{"foo": "bar"}, {"foo": "biz"}]);
    let path = JsonPath::parse("$[? match(@.foo, '|')]").expect("parses JSONPath");
    assert!(path.query(&value).is_empty());
}

#[test]
fn issue_130() {
    let value = json!({"a": [[{"b": 1}]]});
    for (spaced, compact) in [
        ("$ ..b", "$..b"),
        ("$.a\t..[0]", "$.a..[0]"),
        ("$\r\n..*", "$..*"),
        ("$.a[?@ ..b]", "$.a[?@..b]"),
    ] {
        let expected = JsonPath::parse(compact).unwrap().query(&value).all();
        assert!(!expected.is_empty());
        let path = JsonPath::parse(spaced).unwrap();
        assert_eq!(path.query(&value).all(), expected);
    }
    assert!(JsonPath::parse("$.. b").is_err());
}
