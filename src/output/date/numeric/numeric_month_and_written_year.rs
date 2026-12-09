use super::super::occurrence::Located;
use std::collections::HashSet;

use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::YearMonth;
use super::super::candidates::Candidate;
use super::super::partial::{matches_format, partial_state};
use super::super::years::{YearForm, years};
use super::candidates::{numeric_candidates, numeric_month};
use crate::SelectDateExtractorsError;

const EXPECTED_FORMAT: &str = "a numeric month and a year written in words, with no day";

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<YearMonth>>, SelectDateExtractorsError> {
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
                matches.push(Located::new(
                    YearMonth {
                        year: year.value,
                        month: month.value,
                    },
                    [&month.source, &year.source],
                ));
            }
        }
    }
    Ok(matches)
}

pub(in crate::output::date) fn request_state(
    state: &Value,
    role: &str,
    month: &Candidate<u8>,
    year: &Candidate<u16>,
) -> Value {
    let mut request = partial_state(
        state,
        role,
        month.source.jev_location(true),
        EXPECTED_FORMAT,
    );
    request["year_occurrence"] = year.source.jev_location(true);
    request
}
