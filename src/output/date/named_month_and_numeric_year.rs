use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::{NAMED_MONTH_PATTERN, YearMonth, month_number};
use crate::SelectDateExtractorsError;

static NAMED_MONTH_YEAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?ix)\b(?P<month>{NAMED_MONTH_PATTERN})\.?\s+(?:of\s+)?(?P<year>[0-9]{{4}})\b"
    ))
    .expect("valid named month and numeric year regex")
});

pub(super) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<YearMonth>, SelectDateExtractorsError> {
    let mut candidates = Vec::new();
    collect_candidates(state, "", &mut candidates);
    let mut matches = Vec::new();
    for candidate in candidates {
        let candidate_state = json!({
            "original_state": state,
            "occurrence": candidate.location,
        });
        let QuestionAnswers {
            is_calendar_date,
            matches_requested_date,
            has_linked_day: has_no_linked_day,
        } = run_questions(client, candidate_state, role)
            .await
            .map_err(SelectDateExtractorsError)?;

        if is_calendar_date && matches_requested_date && has_no_linked_day {
            matches.push(candidate.year_month);
        }
    }
    Ok(matches)
}

struct Candidate {
    year_month: YearMonth,
    location: Value,
}

define_questions! {
    input: role: &str;

    is_calendar_date: noul {
        instructions: format!("The caller is looking for {role}. In the marked occurrence, are the month name and numeric year used together as a calendar month and year? A complete day is not required."),
        criteria: {
            yes: "The month name and year identify a calendar month in a specific year, such as January 2027 in a booking request.",
            no: "The month word is part of a person's name, such as Jonathan January, or either component serves another purpose, such as a label or identifier.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: format!("Does the marked occurrence supply the month and year for this date goal: {role}? Judge the marked occurrence using the original state."),
        criteria: {
            yes: "The marked month and year belong to the requested event, including when the day is supplied separately.",
            no: "The marked month and year belong to another event or serve a different purpose.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    has_linked_day: noul {
        instructions: format!("Is there an explicit day of the month that, together with the marked month and year, completes the date for this goal: {role}?"),
        criteria: {
            yes: "An explicit day, including one supplied in another turn, belongs to the marked month and year for the requested event.",
            no: "No explicit day belongs to the requested event. A day for a different event or person does not count, even in the same month and year.",
        },
        handle: |answer| -> bool { answer.is_false(0.7) },
    },
}

fn collect_candidates(state: &Value, pointer: &str, candidates: &mut Vec<Candidate>) {
    match state {
        Value::Object(fields) => {
            for (key, value) in fields {
                let key = key.replace('~', "~0").replace('/', "~1");
                collect_candidates(value, &format!("{pointer}/{key}"), candidates);
            }
        }
        Value::Array(items) => {
            for (index, value) in items.iter().enumerate() {
                collect_candidates(value, &format!("{pointer}/{index}"), candidates);
            }
        }
        Value::String(text) => {
            for captures in NAMED_MONTH_YEAR.captures_iter(text) {
                let Some(month) = month_number(&captures["month"]) else {
                    continue;
                };
                let Ok(year) = captures["year"].parse::<u16>() else {
                    continue;
                };
                if year == 0 {
                    continue;
                }
                let occurrence = captures.get(0).expect("whole match");
                candidates.push(Candidate {
                    year_month: YearMonth { year, month },
                    location: json!({
                        "json_pointer": pointer,
                        "text_before": &text[..occurrence.start()],
                        "candidate": occurrence.as_str(),
                        "text_after": &text[occurrence.end()..],
                    }),
                });
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_numeric_years_with_month_names_and_abbreviations() {
        let state = json!(["December 2026, Dec. 2026, November of 2026"]);
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        let dates: Vec<_> = candidates
            .into_iter()
            .map(|candidate| (candidate.year_month.year, candidate.year_month.month))
            .collect();
        assert_eq!(dates, [(2026, 12), (2026, 12), (2026, 11)]);
    }

    #[test]
    fn preserves_name_and_linked_day_context_for_jev() {
        let state = json!([
            "Jonathan January 2026 called.",
            "His previous appointment was 15 December 2026. Follow-up is in January 2027.",
            "January 0000, December 15, December twenty twenty-six",
        ]);
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        assert_eq!(candidates.len(), 3);
        assert_eq!(candidates[0].location["text_before"], "Jonathan ");
        assert_eq!(
            candidates[1].location["text_before"],
            "His previous appointment was 15 "
        );
        assert_eq!(candidates[2].location["candidate"], "January 2027");
    }
}
