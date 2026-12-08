use std::collections::HashSet;

use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::YearMonth;
use super::date_candidates::Candidate;
use super::named_month_with_year::{YearForm, years};
use super::partial_date_candidates::{
    matches_format, numeric_candidates, numeric_month, partial_state,
};
use crate::SelectDateExtractorsError;

const EXPECTED_FORMAT: &str = "a numeric month and a year written in words, with no day";

pub(super) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<YearMonth>, SelectDateExtractorsError> {
    let months = numeric_candidates(state, numeric_month);
    if months.is_empty() {
        return Ok(Vec::new());
    }
    let years = years(state, YearForm::Written);
    let mut matches = Vec::new();
    for month in months {
        let mut accepted_years = HashSet::new();
        for year in &years {
            if accepted_years.contains(&year.value) {
                continue;
            }
            if matches_format(client, request_state(state, role, &month, year)).await? {
                accepted_years.insert(year.value);
                matches.push(YearMonth {
                    year: year.value,
                    month: month.value,
                });
            }
        }
    }
    Ok(matches)
}

pub(super) fn request_state(
    state: &Value,
    role: &str,
    month: &Candidate<u8>,
    year: &Candidate<u16>,
) -> Value {
    let mut request = partial_state(state, role, month.location.clone(), EXPECTED_FORMAT);
    request["year_occurrence"] = year.location.clone();
    request
}
