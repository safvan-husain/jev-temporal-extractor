use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::YearMonth;
use super::super::partial::extract as extract_partial;
use super::candidates::{numeric_candidates, numeric_month, numeric_year};
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<YearMonth>>, SelectDateExtractorsError> {
    extract_partial(
        client,
        state,
        role,
        "a numeric month and numeric year with no day. For a short pair such as 11/26, accept the month-and-year reading only when the context indicates it",
        numeric_candidates(state, parse),
    )
    .await
}

fn parse(text: &str) -> Option<YearMonth> {
    let (month, year) = if let Some((first, second)) = text.split_once(['/', '-', '.']) {
        if first.len() == 4 {
            (second, first)
        } else {
            (first, second)
        }
    } else if (5..=6).contains(&text.len()) {
        text.split_at(text.len() - 4)
    } else {
        return None;
    };

    let month = numeric_month(month)?;
    let year = if year.len() == 2 {
        2000 + year.parse::<u16>().ok()?
    } else {
        numeric_year(year)?
    };
    Some(YearMonth { year, month })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_separated_and_compact_month_years_without_splitting_full_dates() {
        let state = json!(["11/2026; 11-26; 112026; 92026; 2026-11; 13/2026; 11/0000; 12/11/2026"]);
        let dates = numeric_candidates(&state, parse);
        assert_eq!(
            dates
                .into_iter()
                .map(|item| (item.value.month, item.value.year))
                .collect::<Vec<_>>(),
            [(11, 2026), (11, 2026), (11, 2026), (9, 2026), (11, 2026)]
        );
    }
}
