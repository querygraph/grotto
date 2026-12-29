//! `approved-rules-1`: the rules that a person approved in an editor, in a file that a project commits, so that a build can
//! hold the code to them.
//!
//! COMMON.md describes the form, and `editors/core/test/cases/approved-rules-1.json` has how a tool compares such a file with
//! a project. This only compares. A tool never writes the file, and takes no approval from it. The digest decides, and
//! `digest` makes one of what a person reads.
use crate::portable;
use serde_json::Value;
use sha2::{Digest, Sha256};

pub const FORMAT: &str = "approved-rules-1";

/// How a rule that was approved stands against the code as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Standing {
    /// The function has the very rule that was approved.
    Approved,
    /// The function has another rule now.
    Changed,
    /// The function has no rule now, or it is gone, or its file is.
    Gone,
    /// Its file exists and is no part of what was checked, so nothing was compared.
    NotChecked,
}

impl Standing {
    pub fn word(self) -> &'static str {
        match self {
            Standing::Approved => "approved",
            Standing::Changed => "changed",
            Standing::Gone => "gone",
            Standing::NotChecked => "not checked",
        }
    }

    /// Whether a build can pass with it. A rule that wasn't compared fails no build, and the tool says that it wasn't.
    pub fn holds(self) -> bool {
        matches!(self, Standing::Approved | Standing::NotChecked)
    }
}

/// One rule of the file, with how it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Approval {
    /// As the file names it: from the file's own folder, with `/`.
    pub file: String,
    pub function: String,
    pub standing: Standing,
}

/// How each rule in a file of approved rules stands, in the file's order. `text` is the file, and `tool` is the id of the
/// tool that asks.
///
/// `now(file, function)` gives the digest of the rule that the function has now, or nothing if it has none or isn't there.
/// `elsewhere(file)` says whether a file exists that is no part of what was checked. Both get a file as the rules name it.
///
/// The whole file is refused, with words that go after its name, if it is something else, if a rule lacks a part, if a
/// file is named in a way that means nothing on another machine, or if a function has two rules. Nothing in such a file
/// can be relied on.
pub fn compare(
    text: &str,
    tool: &str,
    now: impl Fn(&str, &str) -> Option<String>,
    elsewhere: impl Fn(&str) -> bool,
) -> Result<Vec<Approval>, String> {
    let data: Value = serde_json::from_str(text).map_err(|error| format!("is no JSON ({error})."))?;
    let Some(rules) = data["rules"].as_array().filter(|_| data["format"] == FORMAT && data["tool"] == tool) else {
        return Err(format!("has no rules that were approved for `{tool}`."));
    };
    let mut found: Vec<Approval> = vec![];
    for rule in rules {
        let (Some(file), Some(function), Some(approved)) = (rule["file"].as_str(), rule["function"].as_str(), rule["digest"].as_str()) else {
            return Err("has a rule without a file, a function or a digest.".to_string());
        };
        if !portable(file) || found.iter().any(|each| each.file == file && each.function == function) {
            return Err(format!("names {file} in a way that isn't portable, or twice."));
        }
        let standing = if elsewhere(file) {
            Standing::NotChecked
        } else {
            match now(file, function) {
                None => Standing::Gone,
                Some(now) if now == approved => Standing::Approved,
                Some(_) => Standing::Changed,
            }
        };
        found.push(Approval { file: file.to_string(), function: function.to_string(), standing });
    }
    Ok(found)
}

/// The digest of a rule as a person reads it: the SHA-256 of `canonical`. Whoever approves a rule approves this.
pub fn digest(rule: &Value) -> String {
    Sha256::digest(canonical(rule).as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// JSON with sorted keys, a space after `,` and `:`, and only ASCII, so that the same rule is the same bytes on every
/// machine. The digests that people have approved with Rox are of this form.
pub fn canonical(value: &Value) -> String {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<_> = map.iter().collect();
            entries.sort_by_key(|(key, _)| key.as_str());
            let entries: Vec<String> =
                entries.iter().map(|(key, value)| format!("{}: {}", canonical(&Value::String((*key).clone())), canonical(value))).collect();
            format!("{{{}}}", entries.join(", "))
        }
        Value::Array(items) => format!("[{}]", items.iter().map(canonical).collect::<Vec<_>>().join(", ")),
        Value::String(text) => {
            let mut made = String::from('"');
            for unit in text.encode_utf16() {
                match unit {
                    0x22 => made.push_str("\\\""),
                    0x5c => made.push_str("\\\\"),
                    0x0a => made.push_str("\\n"),
                    0x0d => made.push_str("\\r"),
                    0x09 => made.push_str("\\t"),
                    0x08 => made.push_str("\\b"),
                    0x0c => made.push_str("\\f"),
                    0x20..=0x7f => made.push(char::from(unit as u8)),
                    _ => made.push_str(&format!("\\u{unit:04x}")),
                }
            }
            made + "\""
        }
        other => other.to_string(),
    }
}
