use crate::SelectDateExtractorsError;
use crate::output::{Direction, Duration, ExtractTemporalExpression};
use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

mod fixed_relative_day;
mod full_absolute_numeric_date;
mod named_month_and_numeric_day;
mod named_month_and_numeric_year;
mod named_month_and_written_ordinal_day;
mod named_month_and_written_year;
mod named_month_numeric_day_and_year;
mod named_month_only;
mod named_month_written_ordinal_day_and_numeric_year;
mod named_month_written_ordinal_day_and_written_year;
mod numeric_day_and_month;
mod numeric_day_of_month_only;
mod numeric_month_and_written_year;
mod numeric_month_and_year;
mod numeric_month_only;
mod numeric_year_only;
mod relative_offset_from_today_in_words;
mod relative_offset_in_digits;
mod written_ordinal_day_of_month_only;
mod written_year_only;

pub struct Date {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

pub struct MonthDay {
    pub month: u8,
    pub day: u8,
}

impl MonthDay {
    fn new(month: u8, day: u8) -> Option<Self> {
        let max_day = match month {
            2 => 29,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        };
        (1..=max_day).contains(&day).then_some(Self { month, day })
    }
}

pub struct YearMonth {
    pub year: u16,
    pub month: u8,
}

pub enum DatePartial {
    MonthDay(MonthDay),
    YearMonth(YearMonth),
}

pub enum DateMatch {
    Complete(Date),
    Partial(DatePartial),
    EventAnchored {
        event: String,
        duration: Option<Duration>,
        direction: Direction,
    },
}

impl ExtractTemporalExpression for Date {
    type Match = DateMatch;

    async fn extract(
        client: &TypeSafeClient,
        state: &Value,
        role: &str,
    ) -> Result<Vec<Self::Match>, SelectDateExtractorsError> {
        let QuestionAnswers {
            contains_full_absolute_numeric_date,
            contains_numeric_day_and_month,
            contains_numeric_month_and_year,
            contains_numeric_month_and_written_year,
            contains_named_month_numeric_day_and_year,
            contains_named_month_and_numeric_day,
            contains_named_month_written_ordinal_day_and_numeric_year,
            contains_named_month_written_ordinal_day_and_written_year,
            contains_named_month_and_written_ordinal_day,
            contains_named_month_and_numeric_year,
            contains_named_month_and_written_year,
            contains_named_month_only,
            contains_numeric_month_only,
            contains_numeric_year_only,
            contains_written_year_only,
            contains_numeric_day_of_month_only,
            contains_written_ordinal_day_of_month_only,
            contains_fixed_relative_day,
            contains_relative_offset_in_digits,
            contains_relative_offset_from_today_in_words,
        } = run_questions(client, state.clone())
            .await
            .map_err(SelectDateExtractorsError)?;
        let mut matches = Vec::new();

        if contains_full_absolute_numeric_date {
            matches.extend(
                full_absolute_numeric_date::extract(client, state, role)
                    .await?
                    .into_iter()
                    .map(DateMatch::Complete),
            );
        }

        if contains_numeric_day_and_month {
            matches.extend(
                numeric_day_and_month::extract(client, state, role)
                    .await?
                    .into_iter()
                    .map(|value| DateMatch::Partial(DatePartial::MonthDay(value))),
            );
        }

        if contains_numeric_month_and_year {
            matches.extend(numeric_month_and_year::extract(client, state, role).await?);
        }

        if contains_numeric_month_and_written_year {
            matches.extend(numeric_month_and_written_year::extract(client, state, role).await?);
        }

        if contains_named_month_numeric_day_and_year {
            matches.extend(named_month_numeric_day_and_year::extract(client, state, role).await?);
        }

        if contains_named_month_and_numeric_day {
            matches.extend(
                named_month_and_numeric_day::extract(client, state, role)
                    .await?
                    .into_iter()
                    .map(|value| DateMatch::Partial(DatePartial::MonthDay(value))),
            );
        }

        if contains_named_month_written_ordinal_day_and_numeric_year {
            matches.extend(
                named_month_written_ordinal_day_and_numeric_year::extract(client, state, role)
                    .await?,
            );
        }

        if contains_named_month_written_ordinal_day_and_written_year {
            matches.extend(
                named_month_written_ordinal_day_and_written_year::extract(client, state, role)
                    .await?,
            );
        }

        if contains_named_month_and_written_ordinal_day {
            matches.extend(
                named_month_and_written_ordinal_day::extract(client, state, role)
                    .await?
                    .into_iter()
                    .map(|value| DateMatch::Partial(DatePartial::MonthDay(value))),
            );
        }

        if contains_named_month_and_numeric_year {
            matches.extend(
                named_month_and_numeric_year::extract(client, state, role)
                    .await?
                    .into_iter()
                    .map(|value| DateMatch::Partial(DatePartial::YearMonth(value))),
            );
        }

        if contains_named_month_and_written_year {
            matches.extend(named_month_and_written_year::extract(client, state, role).await?);
        }

        if contains_named_month_only {
            matches.extend(named_month_only::extract(client, state, role).await?);
        }

        if contains_numeric_month_only {
            matches.extend(numeric_month_only::extract(client, state, role).await?);
        }

        if contains_numeric_year_only {
            matches.extend(numeric_year_only::extract(client, state, role).await?);
        }

        if contains_written_year_only {
            matches.extend(written_year_only::extract(client, state, role).await?);
        }

        if contains_numeric_day_of_month_only {
            matches.extend(numeric_day_of_month_only::extract(client, state, role).await?);
        }

        if contains_written_ordinal_day_of_month_only {
            matches.extend(written_ordinal_day_of_month_only::extract(client, state, role).await?);
        }

        if contains_fixed_relative_day {
            matches.extend(fixed_relative_day::extract(client, state, role).await?);
        }

        if contains_relative_offset_in_digits {
            matches.extend(relative_offset_in_digits::extract(client, state, role).await?);
        }

        if contains_relative_offset_from_today_in_words {
            matches
                .extend(relative_offset_from_today_in_words::extract(client, state, role).await?);
        }

        Ok(matches)
    }
}

const NAMED_MONTH_PATTERN: &str = concat!(
    "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|jun(?:e)?|",
    "jul(?:y)?|aug(?:ust)?|sep(?:t(?:ember)?)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?",
);

fn month_number(month: &str) -> Option<u8> {
    let month = match month.get(..3)?.to_ascii_lowercase().as_str() {
        "jan" => 1,
        "feb" => 2,
        "mar" => 3,
        "apr" => 4,
        "may" => 5,
        "jun" => 6,
        "jul" => 7,
        "aug" => 8,
        "sep" => 9,
        "oct" => 10,
        "nov" => 11,
        "dec" => 12,
        _ => return None,
    };
    Some(month)
}

const DATE_CONTEXT_INSTRUCTION: &str = "Treat components in separate turns as one candidate only when they clearly refer to the same date.";

define_questions! {
    contains_full_absolute_numeric_date: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes anything in the state match a numeric date format with day, month, and year?"),
        criteria: {
            yes: "12/11/2026, 12-11-26, 2026-11-12, 12112026, or 121126",
            no: "12/11 because the year is missing; December 15, 2026 because the month is written in words; or tomorrow because it is relative",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_numeric_day_and_month: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a numeric calendar date with a day and month, but no year?"),
        criteria: {
            yes: "12/11, 12-11, 12.11, or 1211",
            no: "12/11/2026 because it includes a year; tomorrow because it is relative; or November 12 because the month is named",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_numeric_month_and_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar date with both month and year written in digits and no linked day?"),
        criteria: {
            yes: "11/2026, 11-2026, 11/26, or 112026",
            no: "12/11/2026 because it includes a day; November 2026 because the month is named; or '11' as the month and 'twenty twenty-six' as the year because the year is written in words",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_numeric_month_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar date with a month written in digits, a linked year written in words, and no linked day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "'12' in answer to 'Which month?' and 'twenty twenty-six' in answer to 'Which year?' for the same date",
            no: "12/2026 because the year is written in digits; December twenty twenty-six because the month is named; or '12' and 'twenty twenty-six' when they refer to different dates",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_numeric_day_and_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written in digits (optionally with an ordinal suffix), and an explicit year?"),
        criteria: {
            yes: "15 December 2026, December 15th, 2026, or the 15th of Dec 2026",
            no: "The fifteenth of December 2026 because the day is written in words; 15/12/2026 because the month is written in digits; December 15 because no year is given; or December 2026 because no day is given",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_and_numeric_day: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a specific calendar date in natural language with a named month and numeric day, but no year?"),
        criteria: {
            yes: "December 15, Dec 15th, 15 December, or the 15th of Dec",
            no: "December 15, 2026 because a year is given; December 2026 because no day is given; or 15/12 because the month is written in digits",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_written_ordinal_day_and_numeric_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written as an ordinal word, and a year written in digits and linked to the same date?"),
        criteria: {
            yes: "the fifteenth of December 2026 or December fifteenth, 2026",
            no: "the fifteenth of December twenty twenty-six because the year is written in words; the fifteenth of December because no year is linked; or 15th of December 2026 because the day is written in digits",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_written_ordinal_day_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written as an ordinal word, and a year written in words and linked to the same date? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "the fifteenth of December twenty twenty-six, or 'the fifteenth of December' followed by 'twenti twnti six' in answer to 'Which year?'",
            no: "the fifteenth of December 2026 because the year is written in digits; the fifteenth of December because no year is linked; or the 15th of December twenty twenty-six because the day is written in digits",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_and_written_ordinal_day: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month and a day written as an ordinal word, with no explicit year linked to that date?"),
        criteria: {
            yes: "the fifteenth of December or December fifteenth",
            no: "the fifteenth of December 2026 or the fifteenth of December twenty twenty-six because a year is linked; 15th of December because the day is written in digits; or December because no day is given",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_and_numeric_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a named calendar month with a linked year written in digits and no linked day?"),
        criteria: {
            yes: "December 2026, Dec 2026, or November of 2026",
            no: "December 15, 2026 because a day is linked; December 15 because no year is given; December twenty twenty-six because the year is written in words; or 12/2026 because the month is written in digits",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a named calendar month with a linked year written in words and no linked day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "December twenty twenty-six, or 'December' followed by 'twenti twnti six' in answer to 'Which year?'",
            no: "December 2026 because the year is written in digits; the fifteenth of December twenty twenty-six because a day is linked; or December because no year is linked",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_named_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar month written as a name or abbreviation with no linked day or year?"),
        criteria: {
            yes: "December or in Dec",
            no: "December 15 or December 2026 because another component is linked; '12' in answer to 'Which month?' because the month is written in digits; or last month because no month is explicitly given",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_numeric_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar month written in digits with no linked day or year, where the context identifies the number as a month?"),
        criteria: {
            yes: "'12' in answer to 'Which month?' or 'month 12' in a calendar context",
            no: "December because the month is named; 12/2026 because a year is linked; or '12' in answer to 'Which day of the month?'",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_numeric_year_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar year written in digits with no linked month or day?"),
        criteria: {
            yes: "2026 or in 2026",
            no: "the year twenty twenty-six because the year is written in words; December 2026 because a month is linked; or next year because no year is explicitly given",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_written_year_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar year written in words with no linked month or day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "the year twenty twenty-six or 'twenti twnti six' in answer to 'Which year?' when no month or day is linked",
            no: "2026 because the year is written in digits; December twenty twenty-six because a month is linked; or next year because no year is explicitly given",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_numeric_day_of_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a day of the month written in digits, optionally with an ordinal suffix, with no linked month or year?"),
        criteria: {
            yes: "the 15th or '15' in answer to 'Which day of the month?'",
            no: "on the fifteenth because the day is written in words; or December 15 because a month is linked",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_written_ordinal_day_of_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a day of the month written as an ordinal word with no linked month or year?"),
        criteria: {
            yes: "on the fifteenth or 'fifteenth' in answer to 'Which day of the month?'",
            no: "the 15th because the day is written in digits; the fifteenth of December because a month is linked; or Monday because it is a weekday",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_fixed_relative_day: noul {
        instructions: "Does the state contain a fixed expression for a single day relative to today?",
        criteria: {
            yes: "today, yesterday, tomorrow, the day before yesterday, or the day after tomorrow",
            no: "in 2 days or two days ago because they use a quantity; next week because it is a period; or tomorrow in 'a week from tomorrow' because it only anchors another date",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_relative_offset_in_digits: noul {
        instructions: "Does the state contain a relative date expressed as a number in digits and a unit of time? either anchored around event or without;",
        criteria: {
            yes: "in 3 days, 2 weeks ago, 1 month from today, or 3 days after surgery",
            no: "in three days; within 3 days; or the stay lasted 3 days because it is a duration",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_relative_offset_from_today_in_words: noul {
        instructions: "Does the state contain a date expressed as an exact offset from today with a quantity written in words?",
        criteria: {
            yes: "in three days, two weeks ago, or a month from today",
            no: "in 3 days because the quantity is written in digits; in a few days because it is approximate; within three days because it gives a window; or a week from tomorrow because it uses a different anchor",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
}

typesafe_sdk::live_typesafe_cases!(
    detects_full_absolute_numeric_date {
        state: serde_json::json!({ "message": "Schedule the visit for 12/11/2026." }),
        expect: {
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.7 },
        },
    },
    detects_numeric_day_and_month {
        state: serde_json::json!({ "message": "Please book the visit for 12/11. I have not chosen a year." }),
        expect: {
            QuestionKey::contains_numeric_day_and_month => noul { yes > 0.7 },
        },
    },
    detects_numeric_month_and_year {
        state: serde_json::json!({ "message": "The membership expires in 11/2026." }),
        expect: {
            QuestionKey::contains_numeric_month_and_year => noul { yes > 0.7 },
        },
    },
    detects_numeric_month_and_written_year {
        state: serde_json::json!({ "message": "Which month should I book? 12. Which year should I book? Twenty twenty-six." }),
        expect: {
            QuestionKey::contains_numeric_month_and_written_year => noul { yes > 0.7 },
        },
    },
    detects_named_month_numeric_day_and_year {
        state: serde_json::json!({ "message": "Please book the visit for 15 December 2026." }),
        expect: {
            QuestionKey::contains_named_month_numeric_day_and_year => noul { yes > 0.7 },
        },
    },
    detects_named_month_and_numeric_day {
        state: serde_json::json!({ "message": "Please book the visit for December 15. I have not chosen a year." }),
        expect: {
            QuestionKey::contains_named_month_and_numeric_day => noul { yes > 0.7 },
        },
    },
    detects_named_month_written_ordinal_day_and_numeric_year {
        state: serde_json::json!({ "message": "Book it for the fifteenth of December 2026." }),
        expect: {
            QuestionKey::contains_named_month_written_ordinal_day_and_numeric_year => noul { yes > 0.7 },
        },
    },
    detects_named_month_written_ordinal_day_and_written_year {
        state: serde_json::json!({ "message": "Book it for the fifteenth of December twenty twenty-six." }),
        expect: {
            QuestionKey::contains_named_month_written_ordinal_day_and_written_year => noul { yes > 0.7 },
        },
    },
    detects_named_month_and_written_ordinal_day {
        state: serde_json::json!({ "message": "Book it for the fifteenth of December. I have not chosen a year." }),
        expect: {
            QuestionKey::contains_named_month_and_written_ordinal_day => noul { yes > 0.7 },
        },
    },
    detects_named_month_and_numeric_year {
        state: serde_json::json!({ "message": "Schedule the renovation in December 2026." }),
        expect: {
            QuestionKey::contains_named_month_and_numeric_year => noul { yes > 0.7 },
        },
    },
    detects_named_month_and_written_year {
        state: serde_json::json!({ "message": "Schedule the renovation in December twenty twenty-six." }),
        expect: {
            QuestionKey::contains_named_month_and_written_year => noul { yes > 0.7 },
        },
    },
    detects_named_month_only {
        state: serde_json::json!({ "message": "Could we book it in December?" }),
        expect: {
            QuestionKey::contains_named_month_only => noul { yes > 0.7 },
        },
    },
    detects_numeric_month_only {
        state: serde_json::json!({ "message": "Which calendar month should I enter? Month 12." }),
        expect: {
            QuestionKey::contains_numeric_month_only => noul { yes > 0.7 },
        },
    },
    detects_numeric_year_only {
        state: serde_json::json!({ "message": "The study began in 2026." }),
        expect: {
            QuestionKey::contains_numeric_year_only => noul { yes > 0.7 },
        },
    },
    detects_written_year_only {
        state: serde_json::json!({ "message": "The study began in the year twenty twenty-six." }),
        expect: {
            QuestionKey::contains_written_year_only => noul { yes > 0.7 },
        },
    },
    detects_numeric_day_of_month_only {
        state: serde_json::json!({ "message": "Which day of the month? The 15th." }),
        expect: {
            QuestionKey::contains_numeric_day_of_month_only => noul { yes > 0.7 },
        },
    },
    detects_written_ordinal_day_of_month_only {
        state: serde_json::json!({ "message": "Which day of the month? The fifteenth." }),
        expect: {
            QuestionKey::contains_written_ordinal_day_of_month_only => noul { yes > 0.7 },
        },
    },
    detects_fixed_relative_day {
        state: serde_json::json!({ "message": "Set the reminder for the day after tomorrow." }),
        expect: {
            QuestionKey::contains_fixed_relative_day => noul { yes > 0.7 },
        },
    },
    detects_relative_offset_in_digits {
        state: serde_json::json!({ "message": "Follow up 3 days after surgery." }),
        expect: {
            QuestionKey::contains_relative_offset_in_digits => noul { yes > 0.7 },
        },
    },
    detects_relative_offset_from_today_in_words {
        state: serde_json::json!({ "message": "Follow up in three days." }),
        expect: {
            QuestionKey::contains_relative_offset_from_today_in_words => noul { yes > 0.7 },
        },
    },
);
