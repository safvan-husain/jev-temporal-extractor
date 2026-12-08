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
        instructions: "Look at the words between [[ and ]] in occurrence.marked_text. Do they identify a calendar month and year in that sentence? A day is not required.",
        criteria: {
            yes: "The marked month and year say when something happened or will happen, regardless of which event it refers to.",
            no: "The marked month is part of a person's name, or either component is used for something other than a calendar date, such as an extension or identifier.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    matches_requested_date: noul {
        instructions: format!("Look at the words between [[ and ]] in occurrence.marked_text. In that sentence, do those words supply the calendar month and year for this date goal: {role}? Use the original state only to resolve what this specific occurrence refers to."),
        criteria: {
            yes: "The marked month and year belong to the requested event, including when the day is supplied separately.",
            no: "The bracketed words belong to another event or are a name, extension, or other identifier. A separate occurrence of the same words used as a date does not count for this occurrence.",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    has_linked_day: noul {
        instructions: format!("Look at the month and year between [[ and ]] in occurrence.marked_text. Is there an explicit day that completes this exact month and year for this date goal: {role}?"),
        criteria: {
            yes: "An explicit day, including one supplied in another turn, belongs to the marked month and year for the requested event.",
            no: "The marked month and year refer to a different event, or no explicit day completes the marked month and year for the requested event. A day linked to a different month and year does not count, even if it belongs to the requested event.",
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
                        "marked_text": format!(
                            "{}[[{}]]{}",
                            &text[..occurrence.start()],
                            occurrence.as_str(),
                            &text[occurrence.end()..],
                        ),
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

#[cfg(test)]
fn live_candidate_state(turn: usize, marked: &str) -> Value {
    let original_state = json!({"turns": [{"speaker": "patient", "text": "I'm Jonathan January. My previous visit was on 15 December 2026."}, {"speaker": "receptionist", "text": "Are you asking about your previous visit or booking a new follow-up?"}, {"speaker": "patient", "text": "Book a new follow-up in January 2027. The referral was issued in November 2026."}, {"speaker": "receptionist", "text": "Which day in January should I book?"}, {"speaker": "patient", "text": "The 12th for the follow-up. The 20th is for my brother's appointment."}]});
    marked_candidate_state(original_state, turn, marked)
}

#[cfg(test)]
fn duplicate_candidate_state(turn: usize) -> Value {
    let original_state = json!({"turns": [
        {"speaker": "receptionist", "text": "Jonathan January 2026 is listed in the directory as the patient's name followed by his extension."},
        {"speaker": "patient", "text": "Please schedule my follow-up in January 2026. I haven't picked a day."}
    ]});
    marked_candidate_state(original_state, turn, "January 2026")
}

#[cfg(test)]
fn marked_candidate_state(original_state: Value, turn: usize, marked: &str) -> Value {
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
    follow_up_month_and_year_with_day_in_another_turn {
        state: live_candidate_state(2, "January 2027"),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { yes > 0.7 },
            QuestionKey::matches_requested_date => noul { yes > 0.7 },
            QuestionKey::has_linked_day => noul { yes > 0.7 },
        },
    },
    month_and_year_of_the_previous_visit {
        state: live_candidate_state(0, "December 2026"),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { yes > 0.7 },
            QuestionKey::matches_requested_date => noul { no > 0.7 },
            QuestionKey::has_linked_day => noul { no > 0.7 },
        },
    },
    month_and_year_of_the_referral {
        state: live_candidate_state(2, "November 2026"),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { yes > 0.7 },
            QuestionKey::matches_requested_date => noul { no > 0.7 },
            QuestionKey::has_linked_day => noul { no > 0.7 },
        },
    },
    duplicate_text_used_in_a_name_and_extension {
        state: duplicate_candidate_state(0),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { no > 0.7 },
            QuestionKey::matches_requested_date => noul { no > 0.7 },
            QuestionKey::has_linked_day => noul { no > 0.7 },
        },
    },
    duplicate_text_used_as_follow_up_month {
        state: duplicate_candidate_state(1),
        input: "the date Jonathan wants for his own follow-up appointment",
        expect: {
            QuestionKey::is_calendar_date => noul { yes > 0.7 },
            QuestionKey::matches_requested_date => noul { yes > 0.7 },
            QuestionKey::has_linked_day => noul { no > 0.7 },
        },
    },
);
