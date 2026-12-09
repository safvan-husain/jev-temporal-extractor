use super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::candidate_state;
use super::candidates::Candidate;
use crate::SelectDateExtractorsError;

pub(super) async fn extract<T>(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
    expected_format: &str,
    candidates: Vec<Candidate<T>>,
) -> Result<Vec<Located<T>>, SelectDateExtractorsError> {
    let mut matches = Vec::new();
    for candidate in candidates {
        let request_state = partial_state(
            state,
            role,
            candidate.source.jev_location(true),
            expected_format,
        );
        if matches_format(client, request_state).await? {
            matches.push(Located::new(candidate.value, [&candidate.source]));
        }
    }
    Ok(matches)
}

pub(super) fn partial_state(
    state: &Value,
    role: &str,
    occurrence: Value,
    expected_format: &str,
) -> Value {
    let mut request_state = candidate_state(state, role, occurrence);
    request_state["expected_format"] = expected_format.into();
    request_state
}

pub(super) async fn matches_format(
    client: &TypeSafeClient,
    state: Value,
) -> Result<bool, SelectDateExtractorsError> {
    let QuestionAnswers {
        is_calendar_date,
        matches_requested_date,
        has_only_marked_components,
    } = run_questions(client, state)
        .await
        .map_err(SelectDateExtractorsError)?;

    Ok(is_calendar_date && matches_requested_date && has_only_marked_components)
}

define_questions! {
    is_calendar_date: noul {
        instructions: "In original_state, do the exact spans between [[ and ]] in occurrence.marked_text and, when supplied, year_occurrence.marked_text express the calendar components described by expected_format? Use the context of each marked span to resolve ambiguous numbers.",
        criteria: {
            yes: "The marked text is used as the specified calendar components. For two marked spans, both refer to the same date, even when they appear in different turns.",
            no: "A marked span is a number with a different purpose, represents different date components, or supplies a component for a different date. Ignore other occurrences with the same wording.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: "Do the exact marked spans supply the calendar components for date_goal? Use original_state to distinguish different people and events and to resolve any correction.",
        criteria: {
            yes: "The marked components belong to the date requested by the caller.",
            no: "A marked component is unrelated, belongs to another date, or was superseded when the goal asks for the final date.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    has_only_marked_components: noul {
        instructions: "For the date described by the marked spans and date_goal, are the components in expected_format the only day, month, or year components explicitly supplied in original_state?",
        criteria: {
            yes: "The requested date supplies exactly the listed components. Extra components belonging to a different date do not count.",
            no: "An additional explicit day, month, or year belongs to this same requested date, including one supplied in another turn.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::numeric::candidates::{numeric_candidates, numeric_month};
    use super::super::numeric::numeric_month_and_written_year::request_state;
    use super::super::years::{YearForm, years};
    use super::*;

    fn numeric_month_state(index: usize) -> Value {
        let original = json!({"turns": [
            "How many sessions were authorized? 12.",
            "Which month should your own follow-up be in? Month 12.",
            "The other patient is booked for 12/11/2026."
        ]});
        let candidate = numeric_candidates(&original, numeric_month)
            .into_iter()
            .nth(index)
            .unwrap();
        partial_state(
            &original,
            "the month of my follow-up",
            candidate.source.jev_location(true),
            "a numeric month",
        )
    }

    fn mixed_year_state() -> Value {
        let original = json!({"turns": [
            "Which month should the follow-up be in? 12.",
            "Which year for the follow-up? Twenty twenty-six."
        ]});
        let month = numeric_candidates(&original, numeric_month).pop().unwrap();
        let year = years(&original, YearForm::Written).pop().unwrap();
        request_state(
            &original,
            "the date requested for my follow-up",
            &month,
            &year,
        )
    }

    typesafe_sdk::live_typesafe_cases!(
        accepts_month_from_the_requested_follow_up {
            state: numeric_month_state(1),
            expect: {
                QuestionKey::is_calendar_date => noul { yes > 0.7 },
                QuestionKey::matches_requested_date => noul { yes > 0.7 },
                QuestionKey::has_only_marked_components => noul { yes > 0.7 },
            },
        },
        rejects_the_same_number_used_as_a_quantity {
            state: numeric_month_state(0),
            expect: {
                QuestionKey::is_calendar_date => noul { yes <= 0.7 },
            },
        },
        links_numeric_month_and_written_year_across_turns {
            state: mixed_year_state(),
            expect: {
                QuestionKey::is_calendar_date => noul { yes > 0.7 },
                QuestionKey::matches_requested_date => noul { yes > 0.7 },
                QuestionKey::has_only_marked_components => noul { yes > 0.7 },
            },
        },
    );
}
