use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::{MonthDay, NAMED_MONTH_PATTERN, month_number};
use crate::SelectDateExtractorsError;

static NAMED_MONTH_DAY: LazyLock<Regex> = LazyLock::new(|| {
    let day = r"[0-9]{1,2}";
    let ordinal = r"(?:st|nd|rd|th)?";
    Regex::new(&format!(
        r"(?ix)\b(?:
            (?P<leading_month>{NAMED_MONTH_PATTERN})\.?\s+(?P<trailing_day>{day}){ordinal}
            |
            (?P<leading_day>{day}){ordinal}\s+(?:of\s+)?(?P<trailing_month>{NAMED_MONTH_PATTERN})
        )\b"
    ))
    .expect("valid named month and numeric day regex")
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
        instructions: "Do the named month and numeric day in the marked occurrence together refer to a calendar date in the original state?",
        criteria: {
            yes: "Both components refer to the same calendar date.",
            no: "The month word is part of a person's name, such as Jonathan January, or either component serves another purpose, such as a label or identifier.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: format!("Does the marked occurrence express this date: {role}? Use the original state to decide what the occurrence refers to."),
        criteria: {
            yes: "The date serves the requested purpose.",
            no: "The occurrence serves a different purpose or does not express the requested date.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    has_linked_year: noul {
        instructions: "Is an explicit year linked to the marked occurrence in the original state?",
        criteria: {
            yes: "An explicit year belongs to this date, including a year supplied in another turn.",
            no: "No explicit year belongs to this date. A year mentioned for a different date does not count.",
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
    let day = day.parse().ok()?;
    MonthDay::new(month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_month_first_and_day_first_forms() {
        let state = json!(["December 15, Dec. 15th, 15 December, the 15th of Dec"]);
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        assert_eq!(candidates.len(), 4);
        assert!(
            candidates.iter().all(|candidate| {
                (candidate.month_day.month, candidate.month_day.day) == (12, 15)
            })
        );
    }

    #[test]
    fn requires_a_numeric_day_and_keeps_name_context_for_ambiguous_matches() {
        let state = json!([
            "The patient is Jonathan January.",
            "Patient Jonathan January 12 called. Follow-up is on January 15."
        ]);
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].location["candidate"], "January 12");
        assert_eq!(candidates[0].location["text_before"], "Patient Jonathan ");
        assert_eq!(candidates[1].location["candidate"], "January 15");
    }

    #[test]
    fn rejects_impossible_days_and_preserves_occurrence_context() {
        let state = json!({
            "text": ["Feb 30; 31 Apr; Feb 29", "For the doctor, May 12. For the patient, May 12."]
        });
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        assert_eq!(candidates.len(), 3);
        assert_eq!(candidates[0].location["candidate"], "Feb 29");
        assert_eq!(candidates[1].location["json_pointer"], "/text/1");
        assert_eq!(candidates[1].location["text_before"], "For the doctor, ");
        assert_eq!(
            candidates[2].location["text_before"],
            "For the doctor, May 12. For the patient, "
        );
    }
}

#[cfg(test)]
fn live_candidate_state(turn: usize, marked: &str) -> Value {
    let original_state = json!({"turns": [{"speaker": "patient", "text": "I'm Jonathan January. The form lists Jonathan January 12 times."}, {"speaker": "patient", "text": "Please book my own follow-up on January 15. My brother's visit is January 20, 2027."}]});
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
    named_month_and_day_for_follow_up {
        state: live_candidate_state(1, "January 15"),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { yes > 0.7 },
            QuestionKey::matches_requested_date => noul { yes > 0.7 },
            QuestionKey::has_linked_year => noul { no > 0.7 },
        },
    },
    surname_next_to_a_number {
        state: live_candidate_state(0, "January 12"),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { no > 0.7 },
            QuestionKey::matches_requested_date => noul { no > 0.7 },
            QuestionKey::has_linked_year => noul { no > 0.7 },
        },
    },
);
