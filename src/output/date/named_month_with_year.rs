use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use super::named_month_candidates::{Candidate, collect};
use super::{Date, MonthDay, candidate_state};
use crate::SelectDateExtractorsError;

pub(super) enum YearForm {
    Numeric,
    Written,
    NumericOrWritten,
}

pub(super) async fn extract_complete(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
    month_days: Vec<Candidate<MonthDay>>,
    year_form: YearForm,
) -> Result<Vec<Date>, SelectDateExtractorsError> {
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
            } = run_questions(client, paired_state(state, role, &month_day.location, year))
                .await
                .map_err(SelectDateExtractorsError)?;
            if is_calendar_date && matches_requested_date {
                accepted_years.insert(year.value);
                matches.push(date);
            }
        }
    }
    Ok(matches)
}

pub(super) fn paired_state(
    state: &Value,
    role: &str,
    occurrence: &Value,
    year: &Candidate<u16>,
) -> Value {
    let mut request_state = candidate_state(state, role, occurrence.clone());
    request_state["year_occurrence"] = year.location.clone();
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

pub(super) fn years(state: &Value, form: YearForm) -> Vec<Candidate<u16>> {
    static NUMERIC: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b[0-9]{4}\b").expect("valid numeric year regex"));
    static WRITTEN: LazyLock<Regex> = LazyLock::new(|| {
        let unit = "one|two|three|four|five|six|seven|eight|nine";
        let teen =
            "ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen";
        let tens = "twent[yi]|twnti|thirty|forty|fifty|sixty|seventy|eighty|ninety";
        let separator = r"(?:\s+|-)";
        let two_digits = format!(r"(?:(?:{tens})(?:{separator}(?:{unit}))?|{teen})");
        let split_tail = format!(r"(?:{two_digits}|(?:oh|zero){separator}(?:{unit}))");
        let tail = format!(r"(?:{split_tail}|{unit})");
        let hundreds = format!(r"(?:{unit})\s+hundred(?:\s+(?:and\s+)?{tail})?");
        Regex::new(&format!(
            r"(?ix)\b(?:
                (?:{unit})\s+thousand(?:\s+(?:and\s+)?(?:{hundreds}|{tail}))?
                |
                {two_digits}{separator}(?:hundred(?:\s+(?:and\s+)?{tail})?|{split_tail})
            )\b"
        ))
        .expect("valid written year regex")
    });

    let mut candidates = Vec::new();
    if matches!(form, YearForm::Numeric | YearForm::NumericOrWritten) {
        candidates.extend(collect(state, &NUMERIC, |captures| {
            let value = captures[0].parse().ok()?;
            (value != 0).then_some(value)
        }));
    }
    if matches!(form, YearForm::Written | YearForm::NumericOrWritten) {
        candidates.extend(collect(state, &WRITTEN, |captures| {
            parse_written_year(&captures[0])
        }));
    }
    candidates
}

fn parse_written_year(text: &str) -> Option<u16> {
    let text = text.to_ascii_lowercase();
    let words: Vec<_> = text
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|word| !word.is_empty() && *word != "and")
        .collect();
    match words.split_first()? {
        (thousands, ["thousand", rest @ ..]) => {
            Some(1000 * number_word(thousands)? + parse_hundreds(rest)?)
        }
        _ => {
            // In a split year such as "twenty twenty-six", the first number is the century.
            let century_len = match words.as_slice() {
                [tens, unit, _, ..]
                    if number_word(tens)? >= 20
                        && number_word(unit).is_some_and(|value| (1..=9).contains(&value)) =>
                {
                    2
                }
                _ => 1,
            };
            let (century, rest) = words.split_at(century_len);
            let rest = rest.strip_prefix(&["hundred"]).unwrap_or(rest);
            Some(100 * parse_two_digits(century)? + parse_two_digits(rest)?)
        }
    }
}

fn parse_hundreds(words: &[&str]) -> Option<u16> {
    match words {
        [hundreds, "hundred", rest @ ..] => {
            Some(100 * number_word(hundreds)? + parse_two_digits(rest)?)
        }
        _ => parse_two_digits(words),
    }
}

fn parse_two_digits(words: &[&str]) -> Option<u16> {
    match words {
        [] => Some(0),
        [first] => number_word(first),
        [first, second] => Some(number_word(first)? + number_word(second)?),
        _ => None,
    }
}

fn number_word(word: &str) -> Option<u16> {
    const SMALL: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    match word {
        "oh" => Some(0),
        "twenti" | "twnti" => Some(20),
        _ => SMALL
            .iter()
            .position(|&value| word == value)
            .map(|index| index as u16)
            .or_else(|| {
                TENS.iter()
                    .position(|&value| word == value)
                    .map(|index| (index as u16 + 2) * 10)
            }),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_written_years_and_preserves_their_locations() {
        let state = json!({"messages": [
            "nineteen ninety-nine; twenty oh six; twenty twenty-six; two thousand",
            "two thousand and six; two thousand one hundred and eight; twenti twnti six",
            "twenty-one twenty-five; nineteen hundred and two; 2026; 0000"
        ]});
        let candidates = years(&state, YearForm::Written);
        assert_eq!(
            candidates.iter().map(|year| year.value).collect::<Vec<_>>(),
            [1999, 2006, 2026, 2000, 2006, 2108, 2026, 2125, 1902],
        );
        assert_eq!(candidates[6].location["json_pointer"], "/messages/1");
        assert_eq!(candidates[6].location["candidate"], "twenti twnti six");
    }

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
        let month_day = super::super::named_month_and_written_ordinal_day::candidates(&original)
            .pop()
            .unwrap();
        let year = years(&original, YearForm::Numeric)
            .into_iter()
            .find(|candidate| candidate.value == year)
            .unwrap();
        paired_state(
            &original,
            "the new follow-up date",
            &month_day.location,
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
