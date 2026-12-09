use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::MonthDay;
use super::super::partial::extract as extract_partial;
use super::candidates::{numeric_candidates, numeric_month, short_number};
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<MonthDay>>, SelectDateExtractorsError> {
    extract_partial(
        client,
        state,
        role,
        "a numeric day and numeric month with no year. A short pair such as 11/26 can instead express a month and two-digit year when the context indicates that format",
        numeric_candidates(state, parse),
    )
    .await
}

fn parse(text: &str) -> Option<MonthDay> {
    let (first, second) = if let Some(parts) = text.split_once(['/', '-', '.']) {
        parts
    } else if text.len() == 4 {
        text.split_at(2)
    } else {
        return None;
    };

    month_day(first, second).or_else(|| month_day(second, first))
}

fn month_day(day: &str, month: &str) -> Option<MonthDay> {
    MonthDay::new(numeric_month(month)?, short_number(day, 31)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_partial_dates_and_skips_complete_dates_and_invalid_values() {
        let state = json!(["12/11; 12-11; 12.11; 1211; 11/29; 29/02; 31/04; 12/11/26; 2026-11-12"]);
        let dates = numeric_candidates(&state, parse);
        assert_eq!(
            dates
                .into_iter()
                .map(|item| (item.value.month, item.value.day))
                .collect::<Vec<_>>(),
            [(11, 12), (11, 12), (11, 12), (11, 12), (11, 29), (2, 29)]
        );
    }
}
