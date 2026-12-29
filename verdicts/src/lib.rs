//! `verdicts-1`: the form in which a tool tells other programs what it found about each function. rat, Rox and Box share
//! this, so that none of them reads or writes it in a way of its own. `approved` does the same for the rules that a person
//! approved.
//!
//! COMMON.md describes the form, and `editors/core/test/cases/verdicts-1.json` has what a reader accepts and refuses. A report
//! that contradicts itself is refused whole, since nothing in it can be trusted then. What is written has its parts in one
//! order, so the same verdicts are always the same bytes.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub mod approved;
pub mod rox_check;

pub const FORMAT: &str = "verdicts-1";

/// One of the five verdicts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Verdict {
    /// All that was asked is proved, for every input that the function allows.
    Proved,
    /// A part is proved, and the report says which part isn't.
    Partial,
    /// An input that the function allows breaks what was asked, and the report has it.
    Refuted,
    /// Something that was asked is not proved.
    Open,
    /// The tool couldn't tell.
    Unknown,
}

impl Verdict {
    pub fn word(self) -> &'static str {
        match self {
            Verdict::Proved => "proved",
            Verdict::Partial => "partial",
            Verdict::Refuted => "refuted",
            Verdict::Open => "open",
            Verdict::Unknown => "unknown",
        }
    }
}

/// Something that was to be proved of a function, and how it stands.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    pub text: String,
    pub verdict: Verdict,
}

/// Something that stands in the way of a proof.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Why {
    /// It without the names in the code, so that it reads the same everywhere and can be counted.
    pub cause: String,
    pub message: String,
    pub file: String,
    pub line: u64,
    /// Another unit that has to get a verdict first.
    #[serde(rename = "waitsFor", default, skip_serializing_if = "Option::is_none")]
    pub waits_for: Option<String>,
}

/// A function and what was found about it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Function {
    /// From the folder of what was checked, with `/`.
    pub file: String,
    pub function: String,
    pub line: u64,
    pub verdict: Verdict,
    /// What was taken for granted. Nobody proved it here.
    pub given: Vec<String>,
    pub asked: Vec<Asked>,
    /// Empty only for a function that is proved.
    pub why: Vec<Why>,
}

/// What one tool found about the functions of one unit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Verdicts {
    pub format: String,
    pub tool: String,
    /// What was checked, such as a package with its version.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "named")]
    pub unit: Option<String>,
    pub functions: Vec<Function>,
}

/// What to count the functions without a verdict by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Cause,
    WaitsFor,
}

/// Whether a path means the same on another machine: it stays below its folder and is written with `/`.
pub fn portable(file: &str) -> bool {
    !(rooted(file) || file.split('/').any(|part| part == ".."))
}

/// Whether a path starts at the root of a machine or at a drive, or is written with `\`.
fn rooted(file: &str) -> bool {
    let drive = file.as_bytes().first().is_some_and(u8::is_ascii_alphabetic) && file.as_bytes().get(1) == Some(&b':');
    file.starts_with(['/', '\\']) || drive || file.contains('\\')
}

impl Verdicts {
    /// A report of `tool` about `unit`, which is left out if it is empty.
    pub fn new(tool: &str, unit: &str, functions: Vec<Function>) -> Verdicts {
        Verdicts { format: FORMAT.to_string(), tool: tool.to_string(), unit: Some(unit.to_string()).filter(|unit| !unit.is_empty()), functions }
    }

    /// Reads a report, and refuses one that is something else or that contradicts itself.
    pub fn read(text: &str) -> Result<Verdicts, String> {
        serde_json::from_str::<Verdicts>(text).map_err(other)?.checked()
    }

    /// The same for a report that is already parsed, such as one inside another document.
    pub fn from_value(report: &Value) -> Result<Verdicts, String> {
        Verdicts::deserialize(report).map_err(other)?.checked()
    }

    /// This report, if a reader would accept it. A tool calls this before it writes one.
    pub fn checked(self) -> Result<Verdicts, String> {
        let named = |name: &String| !name.is_empty();
        if self.format != FORMAT || !named(&self.tool) || !self.unit.as_ref().is_none_or(named) {
            return Err("This is something else.".to_string());
        }
        let mut seen = BTreeSet::new();
        for each in &self.functions {
            let wrong = |what: &str| format!("{} {}: {what}.", each.file, each.function);
            if each.function.is_empty() {
                return Err(wrong("a function without a name"));
            }
            // No name is no file, though nothing in it belongs to one machine.
            let is_place = |file: &str, line: u64| !file.is_empty() && portable(file) && line > 0;
            if !(is_place(&each.file, each.line) && each.why.iter().all(|why| is_place(&why.file, why.line))) {
                return Err(wrong("a place that means nothing elsewhere"));
            }
            let said = each.why.iter().flat_map(|why| [Some(&why.cause), Some(&why.message), why.waits_for.as_ref()]).flatten();
            if !each.given.iter().chain(each.asked.iter().map(|rule| &rule.text)).chain(said).all(named) {
                return Err(wrong("an empty text"));
            }
            let proved = each.verdict == Verdict::Proved;
            if proved && (!each.why.is_empty() || each.asked.iter().any(|rule| rule.verdict != Verdict::Proved)) {
                return Err(wrong("proved, and also not"));
            }
            if !proved && each.why.is_empty() {
                return Err(wrong("no reason"));
            }
            if !seen.insert((&each.file, &each.function)) {
                return Err(wrong("two verdicts"));
            }
        }
        Ok(self)
    }

    /// The report as text, with a line end. The same verdicts are always the same bytes.
    pub fn write(&self) -> String {
        // Writing can't fail: there is no map in it and no number that JSON lacks.
        serde_json::to_string_pretty(self).unwrap_or_default() + "\n"
    }

    /// The functions without a verdict, counted by cause or by what they wait for: the most first, and then by the text.
    /// One that waits for two counts for both.
    pub fn waits(&self, by: By) -> Vec<(String, usize)> {
        let mut counts = BTreeMap::<&str, usize>::new();
        for each in self.functions.iter().filter(|each| each.verdict == Verdict::Unknown) {
            let whats: BTreeSet<&str> = each
                .why
                .iter()
                .filter_map(|why| match by {
                    By::Cause => Some(why.cause.as_str()),
                    By::WaitsFor => why.waits_for.as_deref(),
                })
                .collect();
            whats.into_iter().for_each(|what| *counts.entry(what).or_default() += 1);
        }
        let mut all: Vec<(String, usize)> = counts.into_iter().map(|(what, functions)| (what.to_string(), functions)).collect();
        all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        all
    }
}

/// A name that is there. To leave it out, a report has no such field: `null` names nothing.
fn named<'de, D: serde::Deserializer<'de>>(from: D) -> Result<Option<String>, D::Error> {
    String::deserialize(from).map(Some)
}

fn other(error: serde_json::Error) -> String {
    format!("This is something else: {error}.")
}
