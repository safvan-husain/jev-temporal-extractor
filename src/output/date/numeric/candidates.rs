use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::super::candidates::{Candidate, collect};

pub(in crate::output::date) fn numeric_candidates<T>(
    state: &Value,
    parse: impl Fn(&str) -> Option<T>,
) -> Vec<Candidate<T>> {
    // Scan an entire digit group so a partial date cannot match inside a full date or time.
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b[0-9]+(?:[/.:-][0-9]+)*(?:st|nd|rd|th)?\b")
            .expect("valid numeric date token regex")
    });
    collect(state, &NUMBER, |captures| parse(&captures[0]))
}

pub(in crate::output::date) fn numeric_month(text: &str) -> Option<u8> {
    short_number(text, 12)
}

pub(in crate::output::date) fn short_number(text: &str, max: u8) -> Option<u8> {
    if text.is_empty() || text.len() > 2 {
        return None;
    }
    let value = text.parse().ok()?;
    (1..=max).contains(&value).then_some(value)
}

pub(in crate::output::date) fn numeric_year(text: &str) -> Option<u16> {
    if text.len() != 4 {
        return None;
    }
    let value = text.parse().ok()?;
    (value != 0).then_some(value)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn scans_whole_numeric_values_without_accepting_parts_of_ids_or_dates() {
        let state = json!({"turns": ["ID a12, 12/11/2026, 10:12, 1-800-112-12.", 12, "Month 03."]});
        let candidates = numeric_candidates(&state, numeric_month);
        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate.value)
                .collect::<Vec<_>>(),
            [12, 3]
        );
        assert_eq!(candidates[0].source.json_pointer, "/turns/1");
        assert_eq!(
            candidates[1].source.jev_location(true)["marked_text"],
            "Month [[03]]."
        );
    }
}
