use super::super::occurrence::Located;
use std::collections::HashSet;

use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::super::YearMonth;
use super::super::years::{YearForm, years};
use super::months;
use super::named_month_with_year::paired_state;
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<YearMonth>>, SelectDateExtractorsError> {
    let months = months(state);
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
            let QuestionAnswers {
                is_calendar_date,
                matches_requested_date,
                has_linked_day: has_no_linked_day,
            } = run_questions(client, paired_state(state, role, &month.source, year))
                .await
                .map_err(SelectDateExtractorsError)?;
            if is_calendar_date && matches_requested_date && has_no_linked_day {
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

define_questions! {
    is_calendar_date: noul {
        instructions: "Do the exact spans between [[ and ]] in occurrence.marked_text and year_occurrence.marked_text identify a calendar month and year for the same date in original_state?",
        criteria: {
            yes: "The calendar month and written year belong together, including when the year is supplied in another turn.",
            no: "The marked month is part of a name, the year words have another meaning, or the marked spans refer to different dates. Ignore any other occurrences with the same wording.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: "Do the exact marked month and written year supply the month and year for date_goal? Use original_state to resolve the event and person.",
        criteria: {
            yes: "Both marked spans belong to the date requested by the caller.",
            no: "Either marked span is unrelated to the requested date or belongs to a different event or person.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    has_linked_day: noul {
        instructions: "Is there an explicit day of the month that completes the exact marked month and written year for date_goal?",
        criteria: {
            yes: "An explicit day belongs to the marked month and year for the requested event, including when supplied in another turn.",
            no: "No explicit day completes this date for the requested event. A day linked to another event does not count.",
        },
        handle: |answer| -> bool { answer.is_false(0.7) },
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn written_year_state(message: &str) -> Value {
        let original = json!({"turns": [
            message,
            "Which year for the follow-up?",
            "Twenti twnti six."
        ]});
        let month = months(&original).pop().unwrap();
        let year = years(&original, YearForm::Written).pop().unwrap();
        paired_state(&original, "the date of my follow-up", &month.source, &year)
    }

    typesafe_sdk::live_typesafe_cases!(
        written_year_supplied_later {
            state: written_year_state("Please book my follow-up in December."),
            expect: {
                QuestionKey::is_calendar_date => noul { yes > 0.7 },
                QuestionKey::matches_requested_date => noul { yes > 0.7 },
                QuestionKey::has_linked_day => noul { no > 0.7 },
            },
        },
        explicit_day_completes_the_date {
            state: written_year_state("Please book my follow-up on the fifteenth of December."),
            expect: {
                QuestionKey::is_calendar_date => noul { yes > 0.7 },
                QuestionKey::matches_requested_date => noul { yes > 0.7 },
                QuestionKey::has_linked_day => noul { yes > 0.7 },
            },
        },
    );
}
