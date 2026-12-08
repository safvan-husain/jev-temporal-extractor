use std::sync::LazyLock;

use regex::Regex;
use serde_json::{Value, json};
use typesafe_sdk::{Answer, TypeSafeClient, define_questions, noul};

use super::{Date, routing_state};
use crate::SelectDateExtractorsError;

static NUMERIC_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[0-9]+(?:[/-][0-9]+)*").expect("valid numeric token regex"));

pub(super) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Date>, SelectDateExtractorsError> {
    let mut candidates = Vec::new();
    collect_candidates(state, "", &mut candidates);
    if candidates.is_empty() {
        return Ok(Vec::new());
    }

    let answers = run_questions(client, routing_state(state, role), &candidates)
        .await
        .map_err(SelectDateExtractorsError)?;

    Ok(candidates
        .into_iter()
        .enumerate()
        .filter(|(index, _)| {
            matches!(answers.get(&index.to_string()), Some(Answer::Noul { noul }) if *noul > 0.7)
        })
        .map(|(_, candidate)| candidate.date)
        .collect())
}

struct Candidate {
    date: Date,
    location: Value,
}

define_questions! {
    input: candidates: &[Candidate];
    dynamic: candidates.iter().enumerate().map(|(index, candidate)| {
        (index.to_string(), noul(candidate_instructions(candidate)))
    });
}

fn candidate_instructions(candidate: &Candidate) -> Value {
    json!({
        "question": "Does the marked occurrence express the date for the caller's date_goal? Judge only this occurrence using the surrounding text. Answer no for identifiers and dates that serve a different purpose.",
        "occurrence": candidate.location,
    })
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
        Value::String(text) => scan_text(text, pointer, candidates),
        Value::Number(number) if number.is_u64() => {
            scan_text(&number.to_string(), pointer, candidates);
        }
        _ => {}
    }
}

fn scan_text(text: &str, pointer: &str, candidates: &mut Vec<Candidate>) {
    for token in NUMERIC_TOKEN.find_iter(text) {
        let before = &text[..token.start()];
        let after = &text[token.end()..];
        if before.chars().next_back().is_some_and(is_word_character)
            || after.chars().next().is_some_and(is_word_character)
        {
            continue;
        }
        if let Some(date) = parse_date(token.as_str()) {
            candidates.push(Candidate {
                date,
                location: json!({
                    "json_pointer": pointer,
                    "text_before": before,
                    "candidate": token.as_str(),
                    "text_after": after,
                }),
            });
        }
    }
}

fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

fn parse_date(token: &str) -> Option<Date> {
    let (day, month, year) = if let Some(separator) = token.chars().find(|&c| c == '/' || c == '-')
    {
        let parts: Vec<_> = token.split(separator).collect();
        match parts.as_slice() {
            [year, month, day] if year.len() == 4 => (*day, *month, *year),
            [day, month, year] => (*day, *month, *year),
            _ => return None,
        }
    } else {
        match token.len() {
            6 | 8 => {
                let (first, second, year) = (&token[..2], &token[2..4], &token[4..]);
                return date_from_parts(first, second, year)
                    .or_else(|| date_from_parts(second, first, year));
            }
            _ => return None,
        }
    };

    date_from_parts(day, month, year)
}

fn date_from_parts(day: &str, month: &str, year: &str) -> Option<Date> {
    if !(1..=2).contains(&day.len()) || !(1..=2).contains(&month.len()) {
        return None;
    }
    let day: u8 = day.parse().ok()?;
    let month: u8 = month.parse().ok()?;
    let year: u16 = match year.len() {
        2 => 2000 + year.parse::<u16>().ok()?,
        4 => year.parse().ok()?,
        _ => return None,
    };

    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => return None,
    };
    (year > 0 && (1..=days_in_month).contains(&day)).then_some(Date { year, month, day })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_supported_numeric_formats() {
        for token in ["12/11/2026", "12-11-26", "2026-11-12", "12112026", "121126"] {
            let date = parse_date(token).expect(token);
            assert_eq!((date.year, date.month, date.day), (2026, 11, 12));
        }
    }

    #[test]
    fn collects_compact_month_first_date_like_patient_number() {
        let state = json!({
            "message": "patient number 11222003 booked an appointment 8/12/2026 for 8/12/2026 10 am"
        });
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        assert_eq!(candidates.len(), 3);
        assert_eq!(candidates[0].location["candidate"], "11222003");
        let date = &candidates[0].date;
        assert_eq!((date.year, date.month, date.day), (2003, 11, 22));
    }

    #[test]
    fn rejects_invalid_dates() {
        assert!(parse_date("29/02/2024").is_some());
        for token in ["29/02/2026", "31/04/2026", "12/11-2026", "00/01/2026"] {
            assert!(parse_date(token).is_none(), "{token}");
        }
    }

    #[test]
    fn keeps_separate_occurrences_of_the_same_number() {
        let state =
            json!({"message": "Registration 121126, appointment 121126. Phone 9121126000."});
        let mut candidates = Vec::new();
        collect_candidates(&state, "", &mut candidates);

        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].location["text_before"], "Registration ");
        assert_eq!(
            candidates[1].location["text_before"],
            "Registration 121126, appointment "
        );
    }
}

#[cfg(test)]
mod live_candidate_checks {
    use super::*;

    fn booking_state() -> Value {
        json!({
            "message": "patient number 11222003 booked an appointment 8/12/2026 for 8/12/2026 10 am"
        })
    }

    fn marked_instructions(index: usize) -> Value {
        let mut candidates = Vec::new();
        collect_candidates(&booking_state(), "", &mut candidates);
        candidate_instructions(&candidates[index])
    }

    // The SDK live-case macro uses static question keys. Reuse the production
    // instructions for a single candidate in each test request.
    define_questions! {
        input: instructions: Value;

        matches_requested_date: noul {
            instructions: instructions,
        },
    }

    typesafe_sdk::live_typesafe_cases!(
        accepts_the_appointment_date {
            state: routing_state(&booking_state(), "the date requested for the appointment"),
            input: marked_instructions(2),
            expect: {
                QuestionKey::matches_requested_date => noul { yes > 0.7 },
            },
        },
        rejects_a_date_like_patient_number {
            state: routing_state(&booking_state(), "the date requested for the appointment"),
            input: marked_instructions(0),
            expect: {
                QuestionKey::matches_requested_date => noul { no > 0.7 },
            },
        },
    );
}
