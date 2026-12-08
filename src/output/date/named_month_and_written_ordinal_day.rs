use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::{MonthDay, NAMED_MONTH_PATTERN, month_number};
use crate::SelectDateExtractorsError;

const ORDINAL_DAYS: [&str; 31] = [
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
    "nineteenth",
    "twentieth",
    "twenty-first",
    "twenty-second",
    "twenty-third",
    "twenty-fourth",
    "twenty-fifth",
    "twenty-sixth",
    "twenty-seventh",
    "twenty-eighth",
    "twenty-ninth",
    "thirtieth",
    "thirty-first",
];

static NAMED_MONTH_DAY: LazyLock<Regex> = LazyLock::new(|| {
    let day = ORDINAL_DAYS
        .iter()
        .rev()
        .map(|ordinal| ordinal.replace('-', r"(?:-|\s+)"))
        .collect::<Vec<_>>()
        .join("|");
    Regex::new(&format!(
        r"(?ix)\b(?:
            (?P<leading_month>{NAMED_MONTH_PATTERN})\.?\s+(?P<trailing_day>{day})
            |
            (?P<leading_day>{day})\s+(?:of\s+)?(?P<trailing_month>{NAMED_MONTH_PATTERN})
        )\b"
    ))
    .expect("valid named month and written ordinal day regex")
});

pub(super) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<MonthDay>, SelectDateExtractorsError> {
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
            has_linked_year: has_no_linked_year,
        } = run_questions(client, candidate_state, role)
            .await
            .map_err(SelectDateExtractorsError)?;

        if is_calendar_date && matches_requested_date && has_no_linked_year {
            matches.push(candidate.month_day);
        }
    }
    Ok(matches)
}

struct Candidate {
    month_day: MonthDay,
    location: Value,
}

define_questions! {
    input: role: &str;

    is_calendar_date: noul {
        instructions: format!("The caller is looking for {role}. In the marked occurrence, are the month name and written ordinal used together as a calendar month and day? A year is not required."),
        criteria: {
            yes: "The month name and written ordinal identify a day in that calendar month, such as the fifteenth of December.",
            no: "The month word is part of a person's name, such as Jonathan January, or either component serves another purpose, such as a label or identifier.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: format!("Does the marked occurrence supply the month and day for this date goal: {role}? Judge the marked occurrence using the original state."),
        criteria: {
            yes: "The date serves the requested purpose.",
            no: "The occurrence serves a different purpose or does not express the requested date.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    has_linked_year: noul {
        instructions: format!("Is there an explicit year that, together with the marked month and day, completes the date for this goal: {role}?"),
        criteria: {
            yes: "An explicit year, in digits or words, belongs to the marked month and day for the requested event, including when supplied in another turn.",
            no: "No explicit year belongs to the requested event. A year supplied for a different event or person does not count.",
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
            for captures in NAMED_MONTH_DAY.captures_iter(text) {
                let month = captures
                    .name("leading_month")
                    .or_else(|| captures.name("trailing_month"))
                    .expect("month capture");
                let day = captures
                    .name("leading_day")
                    .or_else(|| captures.name("trailing_day"))
                    .expect("day capture");
                let Some(month_day) = parse_month_day(month.as_str(), day.as_str()) else {
                    continue;
                };
                let occurrence = captures.get(0).expect("whole match");
                candidates.push(Candidate {
                    month_day,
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

fn parse_month_day(month: &str, day: &str) -> Option<MonthDay> {
    let month = month_number(month)?;
    let normalized_day = day
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-");
    let day = ORDINAL_DAYS
        .iter()
        .position(|ordinal| *ordinal == normalized_day)? as u8
        + 1;
    MonthDay::new(month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_written_ordinals_in_both_orders() {
        let state = json!([
            "the fifteenth of December; Dec. twenty-first; twenty ninth of February; May thirty first"
        ]);
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        let dates: Vec<_> = candidates
            .into_iter()
            .map(|candidate| (candidate.month_day.month, candidate.month_day.day))
            .collect();
        assert_eq!(dates, [(12, 15), (12, 21), (2, 29), (5, 31)]);
    }

    #[test]
    fn skips_numeric_and_impossible_days_and_preserves_context() {
        let state = json!({
            "text": "December 15th; February thirtieth; Jonathan January called; follow-up on January first."
        });
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].location["candidate"], "January first");
        assert_eq!(candidates[0].location["json_pointer"], "/text");
        assert_eq!(candidates[0].location["text_after"], ".");
    }
}

#[cfg(test)]
fn live_candidate_state(turn: usize, marked: &str) -> Value {
    let original_state = json!({"turns": [{"speaker": "patient", "text": "I'm Jonathan January. My last visit was the fifteenth of December."}, {"speaker": "receptionist", "text": "Was that December visit in 2025 or 2026?"}, {"speaker": "patient", "text": "The December visit was in 2026. My brother is booked for the twenty-first of January. Could I take the twenty-third of January instead?"}, {"speaker": "receptionist", "text": "Should I move your brother's appointment to the twenty-third?"}, {"speaker": "patient", "text": "No, leave his appointment alone. The twenty-third is for my own follow-up. I still need to confirm the year."}]});
    let mut candidates = Vec::new();
    collect_candidates(&original_state, "", &mut candidates);
    let pointer = format!("/turns/{turn}/text");
    let candidate = candidates
        .into_iter()
        .find(|candidate| {
            candidate.location["json_pointer"] == pointer
                && candidate.location["candidate"] == marked
        })
        .expect("live test candidate");
    json!({"original_state": original_state, "occurrence": candidate.location})
}

typesafe_sdk::live_typesafe_cases!(
    requested_follow_up_without_year {
        state: live_candidate_state(2, "twenty-third of January"),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { yes > 0.7 },
            QuestionKey::matches_requested_date => noul { yes > 0.7 },
            QuestionKey::has_linked_year => noul { no > 0.7 },
        },
    },
    prior_visit_with_year_for_a_different_goal {
        state: live_candidate_state(0, "fifteenth of December"),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { yes > 0.7 },
            QuestionKey::matches_requested_date => noul { no > 0.7 },
            QuestionKey::has_linked_year => noul { no > 0.7 },
        },
    },
);
