pub(super) mod named_month_and_numeric_day;
pub(super) mod named_month_and_numeric_year;
pub(super) mod named_month_and_written_ordinal_day;
pub(super) mod named_month_and_written_year;
pub(super) mod named_month_numeric_day_and_year;
pub(super) mod named_month_only;
mod named_month_with_year;
pub(super) mod named_month_written_ordinal_day_and_numeric_year;
pub(super) mod named_month_written_ordinal_day_and_written_year;

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::candidates::{Candidate, collect};

const NAMED_MONTH_PATTERN: &str = concat!(
    "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|",
    "jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?",
);

fn month_number(month: &str) -> Option<u8> {
    let month = match month.get(..3)?.to_ascii_lowercase().as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => return None,
    };
    Some(month)
}

fn months(state: &Value) -> Vec<Candidate<u8>> {
    static MONTH: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r"(?i)\b(?:{NAMED_MONTH_PATTERN})\b")).expect("valid month regex")
    });
    collect(state, &MONTH, |captures| month_number(&captures[0]))
}
