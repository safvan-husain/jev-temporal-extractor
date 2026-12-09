use super::super::occurrence::Located;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::candidates::{Candidate, collect};
use super::super::partial::extract as extract_partial;
use super::ordinal::{ordinal_day_pattern, parse_ordinal_day};
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<u8>>, SelectDateExtractorsError> {
    extract_partial(
        client,
        state,
        role,
        "a day of the month written as an ordinal word, with no month or year",
        candidates(state),
    )
    .await
}

fn candidates(state: &Value) -> Vec<Candidate<u8>> {
    static ORDINAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(r"(?i)\b(?:{})\b", ordinal_day_pattern()))
            .expect("valid written ordinal day regex")
    });
    collect(state, &ORDINAL, |captures| parse_ordinal_day(&captures[0]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_the_full_two_word_ordinal() {
        let state = serde_json::json!("The twenty first, or the thirty-first.");
        let days = candidates(&state);
        assert_eq!(
            days.into_iter().map(|item| item.value).collect::<Vec<_>>(),
            [21, 31],
        );
    }
}
