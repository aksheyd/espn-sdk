use super::*;

#[test]
fn redact_replaces_secret_strings() {
    let mut value = json!({
        "memberId": "{abc-1}",
        "nested": [{ "x": "pre-{abc-1}-post" }],
        "other": "fine",
    });
    redact_secrets(&mut value, &["{abc-1}".to_string()]);
    assert_eq!(value["memberId"], "[redacted]");
    assert_eq!(value["nested"][0]["x"], "pre-[redacted]-post");
    assert_eq!(value["other"], "fine");
}

#[test]
fn redact_skips_empty_secrets() {
    let mut value = json!({ "a": "hello" });
    redact_secrets(&mut value, &[String::new()]);
    assert_eq!(value["a"], "hello");
}
