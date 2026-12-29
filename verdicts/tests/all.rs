//! The reader against the cases that every reader of `verdicts-1` shares, and the conversion against what Rox said.
use grotto_verdicts::{By, Verdict, Verdicts, rox_check};
use serde_json::{Value, json};

#[test]
fn the_shared_cases_are_read_as_they_say() {
    let all: Value = serde_json::from_str(include_str!("../../editors/core/test/cases/verdicts-1.json")).unwrap();
    let cases = all["cases"].as_array().unwrap();
    assert!(cases.len() > 10);
    for case in cases {
        let mut report = json!({"format": case.get("format").unwrap_or(&json!("verdicts-1")), "tool": "t", "functions": case["functions"]});
        if let Some(unit) = case.get("unit") {
            report["unit"] = unit.clone();
        }
        let why = &case["why"];
        if case["refused"] == true {
            let wrong = Verdicts::from_value(&report).expect_err(&why.to_string());
            // Where a case says why, each reader refuses it in those words.
            let says = case.get("says").map_or("", |says| says.as_str().unwrap());
            assert!(wrong.contains(says), "{why}: {wrong}");
            continue;
        }
        let read = Verdicts::from_value(&report).unwrap_or_else(|wrong| panic!("{why}: {wrong}"));
        assert_eq!(json!(read.waits(By::Cause)), case["waits"], "{why}");
        assert_eq!(json!(read.waits(By::WaitsFor)), *case.get("waitsFor").unwrap_or(&json!([])), "{why}");
        // What is written is read again as the same, and written again as the same bytes.
        let written = read.write();
        assert_eq!(Verdicts::read(&written).unwrap(), read, "{why}");
        assert_eq!(Verdicts::read(&written).unwrap().write(), written, "{why}");
    }
}

/// What Rox's own tests keep: a report of `rox check --json`, and what Rox said of it as `verdicts-1`, for a crate whose root file is in `src`.
/// Rox wrote it with the code that the conversion here was taken from. It is Rox's `rox/tests/verdicts.json`, unchanged.
const KEPT: &str = include_str!("rox.json");

#[test]
fn a_report_of_rox_says_what_rox_said() {
    let kept: Value = serde_json::from_str(KEPT).unwrap();
    let said = rox_check::verdicts(&kept["report"], kept["verdicts"]["unit"].as_str().unwrap(), "src").unwrap();
    assert_eq!(serde_json::to_value(&said).unwrap(), kept["verdicts"]);
    // And byte for byte: what is written here is what Rox printed, which stands in that file two columns further in.
    let printed = said.write().trim_end().replace('\n', "\n  ");
    assert!(KEPT.ends_with(&format!("\n  \"verdicts\": {printed}\n}}\n")));
    assert!(said.functions.len() > 25);
    // Each of the five verdicts is there, and a function has a reason exactly if it isn't proved.
    for verdict in [Verdict::Proved, Verdict::Partial, Verdict::Refuted, Verdict::Open, Verdict::Unknown] {
        assert!(said.functions.iter().any(|each| each.verdict == verdict), "{}", verdict.word());
    }
    assert!(said.functions.iter().all(|each| (each.verdict == Verdict::Proved) == each.why.is_empty()));
    assert_eq!((said.tool.as_str(), said.unit.as_deref()), ("rox", Some("small 1.0")));
}

#[test]
fn a_file_is_named_from_the_folder_of_its_package() {
    // What the report itself has for a folder says where the crate was on one machine, and isn't read.
    let report = |file: &str| {
        let function = json!({"file": file, "line": 3, "id": "f", "safe": "yes", "panics": "never"});
        json!({"format": "rox-check-1", "folder": "/work/small/src", "sources": {}, "functions": [function], "refused": []})
    };
    let named = |folder: &str, file: &str| rox_check::verdicts(&report(file), "", folder).map(|all| all.functions[0].file.clone());
    assert_eq!(named("src", "lib.rs").unwrap(), "src/lib.rs");
    assert_eq!(named("src", "a/b.rs").unwrap(), "src/a/b.rs");
    assert_eq!(named("src", "../build/made.rs").unwrap(), "build/made.rs");
    assert_eq!(named("src/lib", "../../build.rs").unwrap(), "build.rs");
    for top in ["", ".", "./"] {
        assert_eq!(named(top, "lib.rs").unwrap(), "lib.rs", "{top}");
    }
    // A file outside the package has no name that means the same elsewhere.
    for (folder, file) in [("src", "../../other.rs"), ("", "../other.rs"), ("src", "/work/other.rs"), ("src", "..")] {
        assert!(named(folder, file).unwrap_err().contains("lies outside the folder of its package"), "{folder} {file}");
    }
    // And neither has any file, if the folder is one of a machine or lies outside the package.
    for folder in ["/work/small/src", "C:/small/src", "../small/src", "src\\lib"] {
        assert!(named(folder, "lib.rs").unwrap_err().contains("from the folder of its package"), "{folder}");
        let none = json!({"format": "rox-check-1", "functions": []});
        assert!(rox_check::verdicts(&none, "", folder).is_err(), "{folder}");
    }
    assert!(rox_check::verdicts(&json!({"format": "other-1", "functions": []}), "", "src").unwrap_err().starts_with("This is no report"));
    assert!(rox_check::verdicts(&json!({"format": "rox-check-1"}), "", "src").unwrap_err().starts_with("This is no report"));
    // Without a unit, the report names none.
    let plain = rox_check::verdicts(&report("lib.rs"), "", "src").unwrap();
    assert!(plain.unit.is_none() && !plain.write().contains("unit"));
}

#[test]
fn rattle_out_of_time_is_one_cause_whatever_the_minutes() {
    let late = |minutes: u32| {
        format!(
            "Rattle needs more than {minutes} minutes for one step of it. Rox tries that again after a day, once its files change, or with a larger `--minutes`."
        )
    };
    assert!(rox_check::is_late(&late(20)) && rox_check::is_late(&late(240)) && !rox_check::is_late("Rattle can't read this"));
    let function = json!({"file": "lib.rs", "line": 1, "id": "a", "safe": "unknown", "panics": "unknown"});
    let stop = json!({"file": "lib.rs", "line": 1, "message": late(20)});
    let report = json!({"format": "rox-check-1", "sources": {"lib.rs": "h"}, "functions": [function], "refused": [stop]});
    let said = rox_check::verdicts(&report, "small 1.2.0", "src").unwrap();
    assert_eq!(said.waits(By::Cause), [("Rattle needs too long for one step of the crate".to_string(), 1)]);
    assert_eq!((said.functions[0].why[0].message.clone(), said.functions[0].why[0].file.as_str()), (late(20), "src/lib.rs"));
}

#[test]
fn what_is_no_text_is_refused() {
    let function = json!({"file": "a.x", "function": "f", "line": 1, "verdict": "open", "given": [], "asked": [], "why": [{"cause": "c", "message": "m", "file": "a.x", "line": 2}]});
    let report = |change: &dyn Fn(&mut Value)| {
        let mut one = json!({"format": "verdicts-1", "tool": "t", "functions": [function.clone()]});
        change(&mut one);
        Verdicts::from_value(&one)
    };
    assert!(report(&|_| {}).is_ok());
    assert!(report(&|all| all["unit"] = json!("u 1")).is_ok());
    // A unit is a name or isn't there, a text is a text, and a line is a whole number.
    assert!(report(&|all| all["unit"] = json!(null)).is_err());
    assert!(report(&|all| all["unit"] = json!(7)).is_err());
    assert!(report(&|all| all["functions"][0]["why"][0]["cause"] = json!(7)).is_err());
    assert!(report(&|all| all["functions"][0]["given"] = json!([true])).is_err());
    assert!(report(&|all| all["functions"][0]["line"] = json!(1.5)).is_err());
    assert!(report(&|all| all["functions"][0]["why"][0]["line"] = json!(0)).is_err());
    assert!(report(&|all| all["functions"][0]["why"][0]["line"] = json!(-2)).is_err());
    // What a reason waits for can be left out either way.
    assert!(report(&|all| all["functions"][0]["why"][0]["waitsFor"] = json!(null)).is_ok());
    assert!(report(&|all| all["functions"][0]["why"][0]["waitsFor"] = json!("")).is_err());
    // A field that this reader doesn't know is no reason to refuse a report: a later tool may say more.
    assert!(report(&|all| all["functions"][0]["more"] = json!(1)).is_ok());
}

#[test]
fn a_report_that_contradicts_itself_is_not_written() {
    let function = |verdict: Verdict| grotto_verdicts::Function {
        file: "a.x".to_string(),
        function: "f".to_string(),
        line: 1,
        verdict,
        given: vec![],
        asked: vec![],
        why: vec![],
    };
    assert!(Verdicts::new("t", "u 1", vec![function(Verdict::Proved)]).checked().is_ok());
    assert_eq!(Verdicts::new("t", "", vec![function(Verdict::Open)]).checked().unwrap_err(), "a.x f: no reason.");
    assert_eq!(Verdicts::new("t", "", vec![function(Verdict::Proved), function(Verdict::Proved)]).checked().unwrap_err(), "a.x f: two verdicts.");
    assert!(Verdicts::new("", "", vec![]).checked().is_err());
}

#[test]
fn a_verdict_follows_from_the_answers_alone() {
    let plain = rox_check::Answers { safe: "yes", panics: "never", ends: "not asked", rules: vec![] };
    let of = |change: &dyn Fn(&mut rox_check::Answers)| {
        let mut one = plain.clone();
        change(&mut one);
        rox_check::verdict(&one)
    };
    assert_eq!(of(&|_| {}), Verdict::Proved);
    let rule = |text: &'static str, proved: &'static str| rox_check::Ruled { text, proved, is_broken: false };
    // A rule for the callers is not one that Rox was to prove, and a measure without `--ends` isn't either.
    assert_eq!(
        of(&|f| f.rules = vec![rule("requires a > 0", "callers"), rule("decreases n", "not asked"), rule("ensures b", "yes")]),
        Verdict::Proved
    );
    assert_eq!(of(&|f| (f.panics, f.rules) = ("only when its rule says", vec![rule("panics only when a == 0", "yes")])), Verdict::Proved);
    assert_eq!(of(&|f| f.ends = "yes"), Verdict::Proved);
    // A report without an answer about the end didn't ask.
    assert_eq!(of(&|f| f.ends = ""), Verdict::Proved);
    assert_eq!(of(&|f| f.panics = "may"), Verdict::Partial);
    assert_eq!(of(&|f| f.ends = "unknown"), Verdict::Partial);
    assert_eq!(of(&|f| f.safe = "yes, if"), Verdict::Partial);
    assert_eq!(of(&|f| f.rules = vec![rule("ensures b", "no")]), Verdict::Open);
    assert_eq!(of(&|f| f.safe = "no"), Verdict::Open);
    // A call that breaks a rule refutes the function, whatever else is said of it.
    let broken = rox_check::Ruled { text: "ensures b", proved: "no", is_broken: true };
    assert_eq!(of(&|f| (f.safe, f.rules) = ("unknown", vec![rule("ensures a", "yes"), broken])), Verdict::Refuted);
    assert_eq!(of(&|f| f.rules = vec![rule("ensures b", "unknown")]), Verdict::Unknown);
    // Nothing is proved about a function that isn't known to be safe.
    assert_eq!(of(&|f| f.safe = "unknown"), Verdict::Unknown);
}

/// A report can be newer than this code. A word that this code doesn't know must never read as proved.
#[test]
fn a_word_that_this_code_does_not_know_proves_nothing() {
    let plain = rox_check::Answers { safe: "yes", panics: "never", ends: "not asked", rules: vec![] };
    let of = |change: &dyn Fn(&mut rox_check::Answers)| {
        let mut one = plain.clone();
        change(&mut one);
        rox_check::verdict(&one)
    };
    let rule = |text: &'static str, proved: &'static str| rox_check::Ruled { text, proved, is_broken: false };
    assert_eq!(of(&|f| f.safe = "surely"), Verdict::Unknown);
    assert_eq!(of(&|f| f.panics = "surely"), Verdict::Unknown);
    assert_eq!(of(&|f| f.ends = "surely"), Verdict::Partial);
    assert_eq!(of(&|f| f.rules = vec![rule("ensures b", "maybe")]), Verdict::Unknown);
    // The words of one question answer no other.
    assert_eq!(of(&|f| f.panics = "yes"), Verdict::Unknown);
    assert_eq!(of(&|f| f.ends = "never"), Verdict::Partial);
    assert_eq!(of(&|f| f.rules = vec![rule("ensures b", "never")]), Verdict::Unknown);
    assert_eq!(of(&|f| f.safe = "never"), Verdict::Unknown);
    // Panics that a rule is said to speak of, and no such rule: nothing is claimed about them.
    assert_eq!(of(&|f| f.panics = "only when its rule says"), Verdict::Unknown);
    assert_eq!(of(&|f| (f.panics, f.rules) = ("only when its rule says", vec![rule("ensures b", "yes")])), Verdict::Unknown);
    // The same if the rule is there and nobody was to prove it: then neither the panics nor the rule was asked.
    assert_eq!(of(&|f| (f.panics, f.rules) = ("only when its rule says", vec![rule("panics only when a == 0", "not asked")])), Verdict::Unknown);
    assert_eq!(of(&|f| (f.panics, f.rules) = ("only when its rule says", vec![rule("panics only when a == 0", "callers")])), Verdict::Unknown);
    // A rule about the panics in a word that this code doesn't know is asked itself, and unknown.
    assert_eq!(of(&|f| (f.panics, f.rules) = ("only when its rule says", vec![rule("panics only when a == 0", "maybe")])), Verdict::Unknown);
    assert_eq!(of(&|f| (f.panics, f.rules) = ("only when its rule says", vec![rule("panics only when a == 0", "no")])), Verdict::Open);

    // In a report, each such word is asked and unknown, and the reason says which word it was.
    let function = |change: &dyn Fn(&mut Value)| {
        let mut one = json!({"file": "lib.rs", "line": 3, "id": "f", "safe": "yes", "panics": "never", "ends": "not asked", "rules": []});
        change(&mut one);
        let report = json!({"format": "rox-check-1", "sources": {"lib.rs": "h"}, "functions": [one], "refused": [{"file": "lib.rs", "line": 9, "message": "this needs `Thing`, which Rox left out"}]});
        rox_check::verdicts(&report, "", "src").unwrap().functions.remove(0)
    };
    let asked = |of: &grotto_verdicts::Function| of.asked.iter().map(|each| format!("{}: {}", each.text, each.verdict.word())).collect::<Vec<_>>();
    let unread = "an answer that this reader doesn't know";
    let said = function(&|f| f["panics"] = json!("surely"));
    assert_eq!((said.verdict, asked(&said)), (Verdict::Unknown, vec!["safe: proved".to_string(), "never panics: unknown".to_string()]));
    // And not what stopped the rest of the crate, which this function may not wait for at all.
    assert_eq!(said.why.iter().map(|why| why.cause.as_str()).collect::<Vec<_>>(), [unread]);
    assert!(said.why[0].message.starts_with("the report says `surely` of whether it panics"), "{}", said.why[0].message);
    let said = function(&|f| f["ends"] = json!("surely"));
    assert_eq!((said.verdict, asked(&said)[2].as_str(), said.why[0].cause.as_str()), (Verdict::Partial, "ends: unknown", unread));
    let said = function(&|f| f["safe"] = json!("surely"));
    assert_eq!((said.verdict, asked(&said)[0].as_str(), said.why[0].cause.as_str()), (Verdict::Unknown, "safe: unknown", unread));
    let said = function(&|f| f["rules"] = json!([{"line": 2, "text": "ensures b", "proved": "maybe"}]));
    assert_eq!((said.verdict, asked(&said)[2].as_str(), said.why[0].cause.as_str()), (Verdict::Unknown, "ensures b: unknown", unread));
    assert!(said.why[0].message.contains("of the rule `ensures b`"), "{}", said.why[0].message);
    let said = function(&|f| f["panics"] = json!("only when its rule says"));
    assert_eq!((said.verdict, asked(&said)[1].as_str()), (Verdict::Unknown, "never panics: unknown"));
    assert_eq!(said.why[0].cause, "a report that leaves the panics to a rule and has none to prove");
    let said = function(&|f| {
        (f["panics"], f["rules"]) = (json!("only when its rule says"), json!([{"line": 2, "text": "panics only when a == 0", "proved": "callers"}]))
    });
    assert_eq!((said.verdict, asked(&said)), (Verdict::Unknown, vec!["safe: proved".to_string(), "never panics: unknown".to_string()]));
    assert_eq!(said.why[0].cause, "a report that leaves the panics to a rule and has none to prove");
    // With the rule, that question wasn't asked, and the rule was.
    let said = function(&|f| {
        (f["panics"], f["rules"]) = (json!("only when its rule says"), json!([{"line": 2, "text": "panics only when a == 0", "proved": "yes"}]))
    });
    assert_eq!((said.verdict, asked(&said)), (Verdict::Proved, vec!["safe: proved".to_string(), "panics only when a == 0: proved".to_string()]));
}
