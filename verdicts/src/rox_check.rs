//! Rox's reports. `rox check --json` writes `rox-check-1`, and this gives what such a report says as `verdicts-1`.
//!
//! This is the code that `rox verdicts` had for it, moved here so that Rox and whoever keeps a report can share it. The tests
//! hold it to what Rox printed for a report that Rox keeps, byte for byte.
use crate::{Asked, Function, Verdict, Verdicts, Why, portable, rooted};
use serde::Deserialize;
use serde_json::{Map, Value};

/// A reason that Rox or Rattle gave, at a line of the function's file.
#[derive(Clone, Debug, Default, Deserialize)]
struct Reason {
    #[serde(default)]
    line: u64,
    message: String,
}

/// What came of running a rule that isn't proved.
#[derive(Clone, Debug, Default, Deserialize)]
struct Tested {
    /// The call after which the rule doesn't hold, if one was found.
    #[serde(default)]
    broken: Option<String>,
}

/// A rule of a function, and whether it is proved: yes, no, unknown, not asked, or callers for one that each caller has to meet.
#[derive(Clone, Debug, Default, Deserialize)]
struct Rule {
    #[serde(default)]
    line: u64,
    text: String,
    proved: String,
    #[serde(default)]
    tested: Option<Tested>,
}

/// A call that panics.
#[derive(Clone, Debug, Default, Deserialize)]
struct Example {
    call: String,
    #[serde(default)]
    file: String,
    #[serde(default)]
    line: u64,
    message: String,
}

/// A function in a report, with Rox's answers about it.
#[derive(Clone, Debug, Default, Deserialize)]
struct Checked {
    file: String,
    #[serde(default)]
    line: u64,
    /// Its name, with `#2` and so on after the first of that name in a file.
    id: String,
    /// yes, yes if the functions set aside are, no, or unknown
    safe: String,
    /// never, only when its rule says, may, or unknown
    panics: String,
    /// yes, no, unknown or not asked
    #[serde(default)]
    ends: String,
    #[serde(default)]
    reasons: Vec<Reason>,
    #[serde(default)]
    rules: Vec<Rule>,
    #[serde(default)]
    example: Option<Example>,
    /// Rattle assumes that the methods of a type parameter don't panic.
    #[serde(default)]
    assumes_type_parameters: bool,
}

/// A place where Rox stopped.
#[derive(Clone, Debug, Default, Deserialize)]
struct Place {
    file: String,
    #[serde(default)]
    line: u64,
    message: String,
}

/// The parts of a report that say something about a function.
#[derive(Clone, Debug, Deserialize)]
struct Report {
    format: String,
    /// The files that were read, each with its name from the folder of the crate's root file.
    #[serde(default)]
    sources: Map<String, Value>,
    functions: Vec<Checked>,
    #[serde(default)]
    refused: Vec<Place>,
}

/// A file with its name from the folder of the package, and a line in it.
type Spot = (String, u64);

/// The cause when Rattle ran out of time. Rox doesn't know in which step.
const LATE: &str = "Rattle needs too long for one step of the crate";

/// Whether this is what Rox says when Rattle needs too long for a whole crate. The number of minutes in it can differ.
pub fn is_late(message: &str) -> bool {
    message.starts_with("Rattle needs more than ") && message.contains(" minutes for one step of it.")
}

/// The call after which a rule doesn't hold, if Rox ran one.
///
/// Rox runs only a function without a `requires`, so each input is one that the function allows. It runs what rustc builds, with
/// the checks for overflow that the claim is about, and a call that panics counts for nothing. And the call is in the report.
fn breaks(rule: &Rule) -> Option<&str> {
    rule.tested.as_ref()?.broken.as_deref()
}

/// A rule of a function, in the words of a report.
#[derive(Clone, Copy, Debug)]
pub struct Ruled<'a> {
    pub text: &'a str,
    /// yes, no, unknown, not asked, or callers for a rule that each caller has to meet
    pub proved: &'a str,
    /// Whether Rox found a call after which the rule doesn't hold.
    pub is_broken: bool,
}

/// The answers that the verdict on a function follows from, in the words of a report.
#[derive(Clone, Debug, Default)]
pub struct Answers<'a> {
    /// yes, yes if the functions set aside are, no, or unknown
    pub safe: &'a str,
    /// never, only when its rule says, may, or unknown
    pub panics: &'a str,
    /// yes, no, unknown or not asked
    pub ends: &'a str,
    pub rules: Vec<Ruled<'a>>,
}

impl Checked {
    /// What the verdict on this function follows from.
    fn answers(&self) -> Answers<'_> {
        let rules = self.rules.iter().map(|rule| Ruled { text: &rule.text, proved: &rule.proved, is_broken: breaks(rule).is_some() }).collect();
        Answers { safe: &self.safe, panics: &self.panics, ends: &self.ends, rules }
    }
}

/// What a word of a report says about one thing that Rox could be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    /// It was asked, and this is how it stands.
    Stands(Verdict),
    /// It wasn't asked.
    NotAsked,
    /// A word that this code doesn't know. A report can be newer than this code, and nothing follows from such a word.
    Unread,
}

impl Said {
    /// How it stands, if it was asked. What this code can't read was asked and is unknown, so the function isn't proved.
    fn stands(self) -> Option<Verdict> {
        match self {
            Said::Stands(verdict) => Some(verdict),
            Said::NotAsked => None,
            Said::Unread => Some(Verdict::Unknown),
        }
    }
}

// Each of the four below names every word that it knows, and the words of one question answer no other.

/// What a report says about whether a function is safe.
fn safe_said(word: &str) -> Said {
    match word {
        "yes" | "yes, if" => Said::Stands(Verdict::Proved),
        "no" => Said::Stands(Verdict::Open),
        "unknown" => Said::Stands(Verdict::Unknown),
        _ => Said::Unread,
    }
}

/// Whether a rule that Rox was to prove says when the function panics.
fn is_ruled(of: &Answers) -> bool {
    of.rules.iter().any(|rule| rule.text.starts_with("panics") && rule_said(rule) != Said::NotAsked)
}

/// What a report says about whether a function never panics. That isn't asked of a function with a rule of its own that says
/// when it panics, if Rox was to prove that rule. A report that speaks of such a rule and has none to prove claims nothing about
/// the panics.
fn panics_said(of: &Answers) -> Said {
    match of.panics {
        "never" => Said::Stands(Verdict::Proved),
        "may" => Said::Stands(Verdict::Open),
        "unknown" => Said::Stands(Verdict::Unknown),
        "only when its rule says" if is_ruled(of) => Said::NotAsked,
        _ => Said::Unread,
    }
}

/// What a report says about whether a function ends. Rox asks only with `--ends`, and an older report has no such answer.
fn ends_said(word: &str) -> Said {
    match word {
        "yes" => Said::Stands(Verdict::Proved),
        "no" => Said::Stands(Verdict::Open),
        "unknown" => Said::Stands(Verdict::Unknown),
        "not asked" | "" => Said::NotAsked,
        _ => Said::Unread,
    }
}

/// What a report says about a rule. One that a call breaks is refuted. Rox isn't to prove a rule that the callers have to meet,
/// or a measure without `--ends`.
fn rule_said(rule: &Ruled) -> Said {
    match rule.proved {
        _ if rule.is_broken => Said::Stands(Verdict::Refuted),
        "yes" => Said::Stands(Verdict::Proved),
        "no" => Said::Stands(Verdict::Open),
        "unknown" => Said::Stands(Verdict::Unknown),
        "callers" | "not asked" => Said::NotAsked,
        _ => Said::Unread,
    }
}

/// What was to be proved of a function: first what Rox asks by itself, in words that never change, and then the function's rules.
fn asked<'a>(of: &Answers<'a>) -> Vec<(&'a str, Verdict)> {
    let own = [("safe", safe_said(of.safe)), ("never panics", panics_said(of)), ("ends", ends_said(of.ends))];
    let first = own.into_iter().filter_map(|(text, said)| Some((text, said.stands()?)));
    first.chain(of.rules.iter().filter_map(|rule| Some((rule.text, rule_said(rule).stands()?)))).collect()
}

/// One of the five verdicts for a function, from its answers alone. A tool that shows a function in lines of its own can ask
/// here, so that it can't say one thing there and another as data.
pub fn verdict(of: &Answers) -> Verdict {
    let any = |verdict: Verdict| of.rules.iter().any(|rule| rule_said(rule).stands() == Some(verdict));
    let rest = || match (panics_said(of).stands(), ends_said(of.ends).stands()) {
        (Some(Verdict::Open), _) => Verdict::Partial,
        (Some(Verdict::Unknown), _) => Verdict::Unknown,
        _ if any(Verdict::Unknown) => Verdict::Unknown,
        // It was asked whether the function ends, and that isn't proved.
        (_, Some(Verdict::Open | Verdict::Unknown)) => Verdict::Partial,
        _ if of.safe == "yes, if" => Verdict::Partial,
        _ => Verdict::Proved,
    };
    match safe_said(of.safe).stands() {
        _ if any(Verdict::Refuted) => Verdict::Refuted,
        Some(Verdict::Open) => Verdict::Open,
        Some(Verdict::Proved) if any(Verdict::Open) => Verdict::Open,
        Some(Verdict::Proved) => rest(),
        _ => Verdict::Unknown,
    }
}

/// A reason for each word of a report that this code doesn't know. A later Rox may have written such a word.
fn unread(of: &Answers, own: &Spot) -> Vec<Why> {
    let cause = "an answer that this reader doesn't know";
    let said = |what: &str, word: &str| {
        format!("the report says `{word}` of {what}, and this reader doesn't know that answer. A newer Rox may have written it")
    };
    let mut all = vec![];
    if safe_said(of.safe) == Said::Unread {
        all.push(reason(cause, &said("whether it is safe", of.safe), own));
    }
    if panics_said(of) == Said::Unread && of.panics == "only when its rule says" {
        let said =
            "the report says that it panics only when its rule says, and has no such rule that was to be proved. So nothing is said about its panics";
        all.push(reason("a report that leaves the panics to a rule and has none to prove", said, own));
    } else if panics_said(of) == Said::Unread {
        all.push(reason(cause, &said("whether it panics", of.panics), own));
    }
    if ends_said(of.ends) == Said::Unread {
        all.push(reason(cause, &said("whether it ends", of.ends), own));
    }
    for rule in of.rules.iter().filter(|rule| rule_said(rule) == Said::Unread) {
        all.push(reason(cause, &said(&format!("the rule `{}`", rule.text), rule.proved), own));
    }
    all
}

/// What was taken for granted. Nobody proved it here.
fn given(of: &Checked) -> Vec<String> {
    let mut all: Vec<String> = of.rules.iter().filter(|rule| rule.proved == "callers").map(|rule| rule.text.clone()).collect();
    if of.safe == "yes, if" {
        all.push("safe if those set aside are".to_string());
    }
    if of.assumes_type_parameters && of.panics == "never" {
        all.push("never panics if its type parameters' methods don't".to_string());
    }
    all
}

/// The text with `..` for each name in backticks.
pub fn unnamed(text: &str) -> String {
    text.split('`').enumerate().map(|(i, part)| if i % 2 == 1 { "`..`" } else { part }).collect()
}

/// A stop without the names that make it one crate's: `this needs `a` and `b`, and ..: why` becomes
/// `something here needs a crate without a verdict, and why`.
pub fn cause(stop: &str) -> String {
    let said = stop.split_once(' ').filter(|(place, _)| place.contains(':')).map_or(stop, |(_, said)| said);
    if let Some((_, why)) = said.split_once("Rox can't leave it out: ") {
        return format!("something here needs a crate without a verdict, and {}", unnamed(why));
    }
    unnamed(said)
}

/// The other crates that a stop waits for, as it names them: with their versions.
fn waits_for(stop: &str) -> Vec<&str> {
    let needs = stop.split_once("this needs ").and_then(|(_, rest)| rest.split_once(", and Rox")).map_or("", |(needs, _)| needs);
    needs.split('`').skip(1).step_by(2).collect()
}

fn reason(cause: &str, message: &str, (file, line): &Spot) -> Why {
    Why { cause: cause.to_string(), message: message.to_string(), file: file.clone(), line: *line, waits_for: None }
}

/// What stands in the way of a function that isn't proved. There is always something.
///
/// `own` is where the function is, and `at` gives another place in the crate, or the function's if other programs have no name for it.
fn why(of: &Checked, verdict: Verdict, refused: &[Place], own: &Spot, at: &dyn Fn(&str, u64) -> Spot) -> Vec<Why> {
    if verdict == Verdict::Proved {
        return vec![];
    }
    let here = |line: u64| (own.0.clone(), if line == 0 { own.1 } else { line });
    let answers = of.answers();
    let mut all = unread(&answers, own);
    all.extend(of.reasons.iter().map(|each| reason(&unnamed(&each.message), &each.message, &here(each.line))));
    for rule in &of.rules {
        if let Some(call) = breaks(rule) {
            all.push(reason("a call breaks a rule", &format!("wrong after `{call}`: {}", rule.text), &here(rule.line)));
        }
    }
    if let Some(example) = &of.example {
        all.push(reason("a call panics", &format!("`{}` panics: {}", example.call, example.message), &at(&example.file, example.line)));
    }
    // One place can stop a whole crate. Then each function of it waits for that place, and for the crates that the place names.
    if all.is_empty() && verdict == Verdict::Unknown {
        for stop in refused {
            let what = if is_late(&stop.message) { LATE.to_string() } else { cause(&stop.message) };
            let said = reason(&what, &stop.message, &at(&stop.file, stop.line));
            let others = waits_for(&stop.message);
            all.extend(others.iter().map(|other| Why { waits_for: Some(other.to_string()), ..said.clone() }));
            if others.is_empty() {
                all.push(said);
            }
        }
    }
    // With `--ends`, Rox asks whether a function ends only if it never panics, and it can fail to find out. Rattle gives no reason for either.
    if of.ends == "unknown" && verdict != Verdict::Unknown {
        let is_asked = of.panics == "never" && !of.rules.iter().any(|rule| rule.text.starts_with("panics"));
        let (what, said) = if is_asked {
            ("ends isn't confirmed", "Rox couldn't find out whether it ends")
        } else {
            ("ends is asked only of a function that never panics", "Rox asks whether a function ends only if it never panics")
        };
        all.push(reason(what, said, own));
    }
    if all.is_empty() {
        for (text, verdict) in asked(&answers).into_iter().filter(|(_, verdict)| *verdict != Verdict::Proved) {
            let line = of.rules.iter().find(|rule| rule.text == text).map_or(0, |rule| rule.line);
            let (what, said) = match (text, verdict) {
                ("safe", Verdict::Open) => ("not proved safe", "not proved safe".to_string()),
                ("safe", _) => ("safe isn't confirmed", "whether it is safe isn't confirmed".to_string()),
                ("never panics", Verdict::Open) => ("may panic", "may panic".to_string()),
                ("never panics", _) => ("panics aren't confirmed", "whether it panics isn't confirmed".to_string()),
                ("ends", Verdict::Open) => ("may not end", "may not end".to_string()),
                ("ends", _) => ("ends isn't confirmed", "whether it ends isn't confirmed".to_string()),
                (rule, Verdict::Open) => ("a rule isn't proved", format!("`{rule}` isn't proved")),
                (rule, _) => ("a rule isn't confirmed", format!("`{rule}` isn't confirmed")),
            };
            all.push(reason(what, &said, &here(line)));
        }
    }
    if all.is_empty() && of.safe == "yes, if" {
        all.push(reason("functions set aside", "safe if those set aside are", own));
    }
    if all.is_empty() {
        all.push(reason("no verdict", "Rox has no verdict on this function", own));
    }
    all
}

/// A file of a report as other programs name it: from the folder of its package, as in `src/lib.rs`. A report names it from
/// `folder`, where the crate's root file is. None if it lies outside the package.
fn named(folder: &str, file: &str) -> Option<String> {
    if !portable(folder) || rooted(file) {
        return None;
    }
    let mut parts: Vec<&str> = vec![];
    for part in folder.split('/').chain(file.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/")).filter(|said| !said.is_empty() && portable(said))
}

/// What a `rox-check-1` report says, as `verdicts-1`. `unit` names what was checked, such as a crate with its version, and is
/// left out if it is empty.
///
/// `folder` is where the crate's root file is, from the folder of its package: `src` for most crates, and nothing if the two are
/// one folder. The caller has to say it. A report has a `folder` too, but that one says where the crate was on the machine that
/// checked it, so it isn't read here.
///
/// A file is then named from the folder of its package. A report with a function outside that folder is refused, since a list
/// without that function would say less than it seems to.
pub fn verdicts(report: &Value, unit: &str, folder: &str) -> Result<Verdicts, String> {
    let report = Report::deserialize(report).map_err(|error| format!("This is no report of `rox check --json`: {error}."))?;
    if report.format != "rox-check-1" {
        return Err("This is no report of `rox check --json`.".to_string());
    }
    if !portable(folder) {
        return Err(format!("{folder} doesn't say where the crate's root file is from the folder of its package, as `src` does."));
    }
    let public = |file: &str| named(folder, file);
    let mut said = vec![];
    for of in &report.functions {
        let Some(file) = public(&of.file) else {
            return Err(format!("{} lies outside the folder of its package, so Rox has no name for it that means the same elsewhere.", of.file));
        };
        let own = (file, of.line.max(1));
        let at = |file: &str, line: u64| match public(file).filter(|_| line > 0 && report.sources.contains_key(file)) {
            Some(said) => (said, line),
            None => own.clone(),
        };
        let answers = of.answers();
        let found = verdict(&answers);
        let each = asked(&answers).into_iter().map(|(text, verdict)| Asked { text: text.to_string(), verdict }).collect();
        let reasons = why(of, found, &report.refused, &own, &at);
        said.push(Function {
            file: own.0.clone(),
            function: of.id.clone(),
            line: own.1,
            verdict: found,
            given: given(of),
            asked: each,
            why: reasons,
        });
    }
    Verdicts::new("rox", unit, said).checked()
}
