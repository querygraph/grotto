//! The comparison of approved rules against the cases that every tool shares, and the digest of a rule.
use grotto_verdicts::approved::{Standing, canonical, compare, digest};
use serde_json::{Value, json};

#[test]
fn the_shared_cases_are_compared_as_they_say() {
    let all: Value = serde_json::from_str(include_str!("../../editors/core/test/cases/approved-rules-1.json")).unwrap();
    let cases = all["cases"].as_array().unwrap();
    assert!(cases.len() > 10);
    let now = |file: &str, function: &str| all["now"][file][function].as_str().map(str::to_string);
    let elsewhere = |file: &str| all["other"].as_array().unwrap().iter().any(|other| other == file);
    for case in cases {
        let or = |key: &str, usual: &str| case.get(key).cloned().unwrap_or(json!(usual));
        let file = json!({"format": or("format", "approved-rules-1"), "tool": or("tool", "t"), "rules": case["rules"]});
        let found = compare(&file.to_string(), "t", now, elsewhere);
        let why = &case["why"];
        if case["refused"] == true {
            assert!(found.is_err(), "{why}");
            continue;
        }
        let standings: Vec<&str> = found.unwrap_or_else(|wrong| panic!("{why}: {wrong}")).iter().map(|each| each.standing.word()).collect();
        assert_eq!(json!(standings), case["standings"], "{why}");
    }
}

#[test]
fn a_file_that_is_refused_says_why() {
    let (none, nowhere) = (|_: &str, _: &str| None, |_: &str| false);
    let rules = |tool: &str, rules: Value| json!({"format": "approved-rules-1", "tool": tool, "rules": rules}).to_string();
    assert!(compare("{", "t", none, nowhere).unwrap_err().starts_with("is no JSON ("));
    assert_eq!(compare(&rules("u", json!([])), "t", none, nowhere).unwrap_err(), "has no rules that were approved for `t`.");
    let half = json!([{"file": "a.x", "function": "f"}]);
    assert_eq!(compare(&rules("t", half), "t", none, nowhere).unwrap_err(), "has a rule without a file, a function or a digest.");
    let drive = json!([{"file": "C:a.x", "function": "f", "digest": "d"}]);
    assert_eq!(compare(&rules("t", drive), "t", none, nowhere).unwrap_err(), "names C:a.x in a way that isn't portable, or twice.");
}

#[test]
fn a_rule_that_was_not_compared_fails_no_build() {
    assert!(Standing::Approved.holds() && Standing::NotChecked.holds());
    assert!(!Standing::Changed.holds() && !Standing::Gone.holds());
}

#[test]
fn a_rule_has_the_same_digest_everywhere() {
    // The keys in order, a space after each `,` and `:`, and nothing but ASCII, whatever order the keys came in.
    let value = json!({"b": [1, true, "é\"\\\n\t😀\u{7f}~"], "a": {"k": null}});
    assert_eq!(canonical(&value), "{\"a\": {\"k\": null}, \"b\": [1, true, \"\\u00e9\\\"\\\\\\n\\t\\ud83d\\ude00\u{7f}~\"]}");
    let rules = ["requires size > 0", "ensures { n => n >= rows / size }"];
    let rule = json!({"signature": "pub fn count(rows: u64, size: u64) -> u64", "function": "count", "rules": rules});
    assert_eq!(digest(&rule), "919ad8de7a6b358a6b6d81ae632a093db81299cb8c798385b6a0e7e067ac1338");
}
