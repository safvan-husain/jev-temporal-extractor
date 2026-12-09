use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::super::candidate_state;
use super::months;
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<u8>>, SelectDateExtractorsError> {
    let mut matches = Vec::new();
    for month in months(state) {
        let QuestionAnswers {
            is_calendar_month,
            matches_requested_date,
            has_linked_day_or_year: has_no_linked_day_or_year,
        } = run_questions(
            client,
            candidate_state(state, role, month.source.jev_location(true)),
        )
        .await
        .map_err(SelectDateExtractorsError)?;
        if is_calendar_month && matches_requested_date && has_no_linked_day_or_year {
            matches.push(Located::new(month.value, [&month.source]));
        }
    }
    Ok(matches)
}

define_questions! {
    is_calendar_month: noul {
        instructions: "Is the word between [[ and ]] in occurrence.marked_text used as a calendar month in original_state?",
        criteria: {
            yes: "The marked word is a calendar month name or abbreviation.",
            no: "The marked word is part of a person's name, a label, or a different word sense such as the verb may.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: "Does the exact marked month supply the month for date_goal? Use original_state to resolve which person and event it refers to.",
        criteria: {
            yes: "The marked month belongs to the date requested by the caller.",
            no: "The marked word is unrelated to the goal or gives a month for a different date.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    has_linked_day_or_year: noul {
        instructions: "Does an explicit day or year belong to the exact marked month for date_goal?",
        criteria: {
            yes: "At least one explicit day or year is linked to the marked month for the requested date, including in another turn.",
            no: "Neither a day nor a year is stated for that date. Ignore components of other dates.",
        },
        handle: |answer| -> bool { answer.is_false(0.7) },
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn january_state(index: usize) -> Value {
        let original = json!({"message": "I'm Jonathan January. Can we book my follow-up in January? My brother goes in June 2026."});
        let month = months(&original).into_iter().nth(index).unwrap();
        candidate_state(
            &original,
            "the date of Jonathan's follow-up",
            month.source.jev_location(true),
        )
    }

    #[test]
    fn marks_duplicate_month_names_independently() {
        assert_eq!(
            january_state(0)["occurrence"]["marked_text"],
            "I'm Jonathan [[January]]. Can we book my follow-up in January? My brother goes in June 2026."
        );
        assert_eq!(
            january_state(1)["occurrence"]["marked_text"],
            "I'm Jonathan January. Can we book my follow-up in [[January]]? My brother goes in June 2026."
        );
    }

    typesafe_sdk::live_typesafe_cases!(
        rejects_month_used_as_a_surname {
            state: january_state(0),
            expect: {
                QuestionKey::is_calendar_month => noul { yes <= 0.7 },
            },
        },
        accepts_requested_month_without_a_day_or_year {
            state: january_state(1),
            expect: {
                QuestionKey::is_calendar_month => noul { yes > 0.7 },
                QuestionKey::matches_requested_date => noul { yes > 0.7 },
                QuestionKey::has_linked_day_or_year => noul { no > 0.7 },
            },
        },
    );
}
