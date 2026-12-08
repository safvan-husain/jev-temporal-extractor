use std::sync::LazyLock;

use regex::{Captures, Regex};
use serde_json::{Value, json};

use super::{NAMED_MONTH_PATTERN, month_number};

pub(super) struct Candidate<T> {
    pub(super) value: T,
    pub(super) location: Value,
}

pub(super) fn months(state: &Value) -> Vec<Candidate<u8>> {
    static MONTH: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r"(?i)\b(?:{NAMED_MONTH_PATTERN})\b")).expect("valid month regex")
    });
    collect(state, &MONTH, |captures| month_number(&captures[0]))
}

pub(super) fn collect<T>(
    state: &Value,
    pattern: &Regex,
    parse: impl Fn(&Captures<'_>) -> Option<T>,
) -> Vec<Candidate<T>> {
    let mut candidates = Vec::new();
    scan(state, "", pattern, &parse, &mut candidates);
    candidates
}

fn scan<T>(
    state: &Value,
    pointer: &str,
    pattern: &Regex,
    parse: &impl Fn(&Captures<'_>) -> Option<T>,
    candidates: &mut Vec<Candidate<T>>,
) {
    match state {
        Value::Object(fields) => {
            for (key, value) in fields {
                let key = key.replace('~', "~0").replace('/', "~1");
                scan(
                    value,
                    &format!("{pointer}/{key}"),
                    pattern,
                    parse,
                    candidates,
                );
            }
        }
        Value::Array(items) => {
            for (index, value) in items.iter().enumerate() {
                scan(
                    value,
                    &format!("{pointer}/{index}"),
                    pattern,
                    parse,
                    candidates,
                );
            }
        }
        Value::String(value) => scan_text(value, pointer, pattern, parse, candidates),
        Value::Number(value) if value.is_u64() => {
            scan_text(&value.to_string(), pointer, pattern, parse, candidates);
        }
        _ => {}
    }
}

fn scan_text<T>(
    text: &str,
    pointer: &str,
    pattern: &Regex,
    parse: &impl Fn(&Captures<'_>) -> Option<T>,
    candidates: &mut Vec<Candidate<T>>,
) {
    for captures in pattern.captures_iter(text) {
        let Some(value) = parse(&captures) else {
            continue;
        };
        let occurrence = captures.get(0).expect("whole match");
        let before = &text[..occurrence.start()];
        let after = &text[occurrence.end()..];
        let matched = occurrence.as_str();
        candidates.push(Candidate {
            value,
            location: json!({
                "json_pointer": pointer,
                "text_before": before,
                "candidate": matched,
                "marked_text": format!("{before}[[{matched}]]{after}"),
                "text_after": after,
            }),
        });
    }
}
