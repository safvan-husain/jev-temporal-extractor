use super::super::occurrence::{Located, SourceSpan};
use std::collections::HashSet;

use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::super::candidates::Candidate;
use super::super::years::{YearForm, years};
use super::super::{Date, MonthDay, candidate_state};
use crate::SelectDateExtractorsError;

pub(super) async fn extract_complete(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
    month_days: Vec<Candidate<MonthDay>>,
    year_form: YearForm,
) -> Result<Vec<Located<Date>>, SelectDateExtractorsError> {
    if month_days.is_empty() {
        return Ok(Vec::new());
    }
    let years = years(state, year_form);
    let mut matches = Vec::new();
    for month_day in month_days {
        let mut accepted_years = HashSet::new();
        for year in &years {
            let Some(date) = Date::new(year.value, month_day.value.month, month_day.value.day)
            else {
                continue;
            };
            if accepted_years.contains(&year.value) {
                continue;
            }
            let QuestionAnswers {
                is_calendar_date,
                matches_requested_date,
            } = run_questions(client, paired_state(state, role, &month_day.source, year))
                .await
                .map_err(SelectDateExtractorsError)?;
            if is_calendar_date && matches_requested_date {
                accepted_years.insert(year.value);
                matches.push(Located::new(date, [&month_day.source, &year.source]));
            }
        }
    }
    Ok(matches)
}

pub(super) fn paired_state(
    state: &Value,
    role: &str,
    occurrence: &SourceSpan,
    year: &Candidate<u16>,
) -> Value {
    let mut request_state = candidate_state(state, role, occurrence.jev_location(true));
    request_state["year_occurrence"] = year.source.jev_location(true);
    request_state
}

define_questions! {
    is_calendar_date: noul {
        instructions: "Look only at the exact spans between [[ and ]] in occurrence.marked_text and year_occurrence.marked_text. Do the marked month and day and the marked year together specify a single calendar date in original_state?",
        criteria: {
            yes: "The marked month and day form a date and the marked year completes that same date, including when the year is supplied in another turn.",
            no: "A marked span is a name, label, or identifier, or the marked year belongs to a different date. An unmarked occurrence of the same words or number does not count.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: "Do the exact marked month and day and the exact marked year together supply the date for date_goal? Use original_state to resolve which event and person each marked span refers to.",
        criteria: {
            yes: "Both marked spans refer to the date sought by the caller.",
            no: "Either marked span belongs to a different event or person, is unrelated to a date, or was superseded when the caller is asking for the final date.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn validates_full_dates() {
        assert!(Date::new(2024, 2, 29).is_some());
        assert!(Date::new(1900, 2, 29).is_none());
        assert!(Date::new(2000, 2, 29).is_some());
        assert!(Date::new(2026, 4, 31).is_none());
    }

    fn rollover_state(year: u16) -> Value {
        let original = json!({"turns": [
            "My previous checkup was the fifteenth of December 2025.",
            "Please schedule my follow-up for the fifteenth of December.",
            "Which year for the follow-up?",
            "2026, please."
        ]});
        let month_day =
            crate::output::date::named::named_month_and_written_ordinal_day::candidates(&original)
                .pop()
                .unwrap();
        let year = years(&original, YearForm::Numeric)
            .into_iter()
            .find(|candidate| candidate.value == year)
            .unwrap();
        paired_state(
            &original,
            "the new follow-up date",
            &month_day.source,
            &year,
        )
    }

    #[test]
    fn marks_the_day_and_year_separately_when_the_year_is_supplied_later() {
        let state = rollover_state(2026);
        assert_eq!(state["occurrence"]["json_pointer"], "/turns/1");
        assert_eq!(state["occurrence"]["candidate"], "fifteenth of December");
        assert_eq!(state["year_occurrence"]["json_pointer"], "/turns/3");
        assert_eq!(state["year_occurrence"]["marked_text"], "[[2026]], please.");
        assert_eq!(state["date_goal"], "the new follow-up date");
    }

    typesafe_sdk::live_typesafe_cases!(
        linked_year_in_later_turn {
            state: rollover_state(2026),
            expect: {
                QuestionKey::is_calendar_date => noul { yes > 0.7 },
                QuestionKey::matches_requested_date => noul { yes > 0.7 },
            },
        },
        rejects_year_from_the_prior_visit {
            state: rollover_state(2025),
            expect: {
                QuestionKey::is_calendar_date => noul { yes <= 0.7 },
                QuestionKey::matches_requested_date => noul { yes <= 0.7 },
            },
        },
    );
}
