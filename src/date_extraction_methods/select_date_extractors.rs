use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use crate::SelectDateExtractorsError;

#[cfg(test)]
use serde_json::json;

const DATE_CONTEXT_INSTRUCTION: &str = "Treat components in separate turns as one candidate only when they clearly refer to the same date.";

pub(crate) async fn select_date_extractors(
    client: &TypeSafeClient,
    state: impl Into<Value>,
) -> Result<(), SelectDateExtractorsError> {
    let QuestionAnswers {
        contains_date_like_reference_used_for_non_date_purpose: _,
        contains_full_absolute_numeric_date,
        contains_numeric_day_and_month: _,
        contains_numeric_month_and_year: _,
        contains_numeric_month_and_written_year: _,
        contains_named_month_numeric_day_and_year: _,
        contains_named_month_and_numeric_day: _,
        contains_named_month_written_ordinal_day_and_numeric_year: _,
        contains_named_month_written_ordinal_day_and_written_year: _,
        contains_named_month_and_written_ordinal_day: _,
        contains_named_month_and_numeric_year: _,
        contains_named_month_and_written_year: _,
        contains_named_month_only: _,
        contains_numeric_month_only: _,
        contains_numeric_year_only: _,
        contains_written_year_only: _,
        contains_numeric_day_of_month_only: _,
        contains_written_ordinal_day_of_month_only: _,
        contains_fixed_relative_day: _,
        contains_relative_offset_in_digits: _,
        contains_relative_offset_from_today_in_words: _,
        // place: _,
    } = run_questions(client, state)
        .await
        .map_err(SelectDateExtractorsError)?;

    Ok(())
}

define_questions! {
    contains_date_like_reference_used_for_non_date_purpose: noul {
        instructions: "Does the state contain any date-like text used to mean something other than a date?",
        criteria: {
            yes: "Date-like text used as a doctor ID, registration ID, phone number, invoice number, or part of a person's name such as Jonathan December",
            no: "The only date-like text refers to dates, or there is no date-like text",
        },
    },
    contains_full_absolute_numeric_date: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes anything in the state match a numeric date format with day, month, and year?"),
        criteria: {
            yes: "12/11/2026, 12-11-26, 2026-11-12, 12112026, or 121126",
            no: "12/11 because the year is missing; December 15, 2026 because the month is written in words; or tomorrow because it is relative",
        },
    },
    contains_numeric_day_and_month: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a numeric calendar date with a day and month, but no year?"),
        criteria: {
            yes: "12/11, 12-11, 12.11, or 1211",
            no: "12/11/2026 because it includes a year; tomorrow because it is relative; or November 12 because the month is named",
        },
    },
    contains_numeric_month_and_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar date with both month and year written in digits and no linked day?"),
        criteria: {
            yes: "11/2026, 11-2026, 11/26, or 112026",
            no: "12/11/2026 because it includes a day; November 2026 because the month is named; or '11' as the month and 'twenty twenty-six' as the year because the year is written in words",
        },
    },
    contains_numeric_month_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar date with a month written in digits, a linked year written in words, and no linked day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "'12' in answer to 'Which month?' and 'twenty twenty-six' in answer to 'Which year?' for the same date",
            no: "12/2026 because the year is written in digits; December twenty twenty-six because the month is named; or '12' and 'twenty twenty-six' when they refer to different dates",
        },
    },
    contains_named_month_numeric_day_and_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written in digits (optionally with an ordinal suffix), and an explicit year?"),
        criteria: {
            yes: "15 December 2026, December 15th, 2026, or the 15th of Dec 2026",
            no: "The fifteenth of December 2026 because the day is written in words; 15/12/2026 because the month is written in digits; December 15 because no year is given; or December 2026 because no day is given",
        },
    },
    contains_named_month_and_numeric_day: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a specific calendar date in natural language with a named month and numeric day, but no year?"),
        criteria: {
            yes: "December 15, Dec 15th, 15 December, or the 15th of Dec",
            no: "December 15, 2026 because a year is given; December 2026 because no day is given; or 15/12 because the month is written in digits",
        },
    },
    contains_named_month_written_ordinal_day_and_numeric_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written as an ordinal word, and a year written in digits and linked to the same date?"),
        criteria: {
            yes: "the fifteenth of December 2026 or December fifteenth, 2026",
            no: "the fifteenth of December twenty twenty-six because the year is written in words; the fifteenth of December because no year is linked; or 15th of December 2026 because the day is written in digits",
        },
    },
    contains_named_month_written_ordinal_day_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month, a day written as an ordinal word, and a year written in words and linked to the same date? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "the fifteenth of December twenty twenty-six, or 'the fifteenth of December' followed by 'twenti twnti six' in answer to 'Which year?'",
            no: "the fifteenth of December 2026 because the year is written in digits; the fifteenth of December because no year is linked; or the 15th of December twenty twenty-six because the day is written in digits",
        },
    },
    contains_named_month_and_written_ordinal_day: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a date with a named month and a day written as an ordinal word, with no explicit year linked to that date?"),
        criteria: {
            yes: "the fifteenth of December or December fifteenth",
            no: "the fifteenth of December 2026 or the fifteenth of December twenty twenty-six because a year is linked; 15th of December because the day is written in digits; or December because no day is given",
        },
    },
    contains_named_month_and_numeric_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a named calendar month with a linked year written in digits and no linked day?"),
        criteria: {
            yes: "December 2026, Dec 2026, or November of 2026",
            no: "December 15, 2026 because a day is linked; December 15 because no year is given; December twenty twenty-six because the year is written in words; or 12/2026 because the month is written in digits",
        },
    },
    contains_named_month_and_written_year: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a named calendar month with a linked year written in words and no linked day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "December twenty twenty-six, or 'December' followed by 'twenti twnti six' in answer to 'Which year?'",
            no: "December 2026 because the year is written in digits; the fifteenth of December twenty twenty-six because a day is linked; or December because no year is linked",
        },
    },
    contains_named_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar month written as a name or abbreviation with no linked day or year?"),
        criteria: {
            yes: "December or in Dec",
            no: "December 15 or December 2026 because another component is linked; '12' in answer to 'Which month?' because the month is written in digits; or last month because no month is explicitly given",
        },
    },
    contains_numeric_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar month written in digits with no linked day or year, where the context identifies the number as a month?"),
        criteria: {
            yes: "'12' in answer to 'Which month?' or 'month 12' in a calendar context",
            no: "December because the month is named; 12/2026 because a year is linked; or '12' in answer to 'Which day of the month?'",
        },
    },
    contains_numeric_year_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar year written in digits with no linked month or day?"),
        criteria: {
            yes: "2026 or in 2026",
            no: "the year twenty twenty-six because the year is written in words; December 2026 because a month is linked; or next year because no year is explicitly given",
        },
    },
    contains_written_year_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a calendar year written in words with no linked month or day? Accept misspelled year words only when their meaning is clear in context."),
        criteria: {
            yes: "the year twenty twenty-six or 'twenti twnti six' in answer to 'Which year?' when no month or day is linked",
            no: "2026 because the year is written in digits; December twenty twenty-six because a month is linked; or next year because no year is explicitly given",
        },
    },
    contains_numeric_day_of_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a day of the month written in digits, optionally with an ordinal suffix, with no linked month or year?"),
        criteria: {
            yes: "the 15th or '15' in answer to 'Which day of the month?'",
            no: "on the fifteenth because the day is written in words; or December 15 because a month is linked",
        },
    },
    contains_written_ordinal_day_of_month_only: noul {
        instructions: format!("{DATE_CONTEXT_INSTRUCTION}\n\nDoes the state contain a day of the month written as an ordinal word with no linked month or year?"),
        criteria: {
            yes: "on the fifteenth or 'fifteenth' in answer to 'Which day of the month?'",
            no: "the 15th because the day is written in digits; the fifteenth of December because a month is linked; or Monday because it is a weekday",
        },
    },
    contains_fixed_relative_day: noul {
        instructions: "Does the state contain a fixed expression for a single day relative to today?",
        criteria: {
            yes: "today, yesterday, tomorrow, the day before yesterday, or the day after tomorrow",
            no: "in 2 days or two days ago because they use a quantity; next week because it is a period; or tomorrow in 'a week from tomorrow' because it only anchors another date",
        },
    },
    contains_relative_offset_in_digits: noul {
        instructions: "Does the state contain a relative date expressed as a number in digits and a unit of time? either anchored around event or without;",
        criteria: {
            yes: "in 3 days, 2 weeks ago, 1 month from today, or 3 days after surgery",
            no: "in three days; within 3 days; or the stay lasted 3 days because it is a duration",
        },
    },
    contains_relative_offset_from_today_in_words: noul {
        instructions: "Does the state contain a date expressed as an exact offset from today with a quantity written in words?",
        criteria: {
            yes: "in three days, two weeks ago, or a month from today",
            no: "in 3 days because the quantity is written in digits; in a few days because it is approximate; within three days because it gives a window; or a week from tomorrow because it uses a different anchor",
        },
    },
    // place: noul {
    //     instructions: "",
    // },
}

typesafe_sdk::live_typesafe_cases! {
    expect: {
        QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { confidence >= 0.80 },
        QuestionKey::contains_full_absolute_numeric_date => noul { confidence >= 0.80 },
        QuestionKey::contains_numeric_day_and_month => noul { confidence >= 0.80 },
    },
    fixed_relative_day {
        state: json!({ "message": "Can we meet the day after tomorrow?" }),
        expect: {
            QuestionKey::contains_fixed_relative_day => noul { yes > 0.80 },
            QuestionKey::contains_relative_offset_in_digits => noul { yes < 0.80 },
            QuestionKey::contains_relative_offset_from_today_in_words => noul { yes < 0.80 },
        },
    },
    relative_offset_from_today_in_digits {
        state: json!({ "message": "Can we meet in 3 days?" }),
        expect: {
            QuestionKey::contains_fixed_relative_day => noul { yes < 0.80 },
            QuestionKey::contains_relative_offset_in_digits => noul { yes > 0.80 },
            QuestionKey::contains_relative_offset_from_today_in_words => noul { yes < 0.80 },
        },
    },
    relative_offset_from_event_in_digits {
        state: json!({ "message": "Can we meet 3 days after surgery?" }),
        expect: {
            QuestionKey::contains_relative_offset_in_digits => noul { yes > 0.80 },
        },
    },
    relative_offset_from_today_in_words {
        state: json!({ "message": "The appointment was two weeks ago." }),
        expect: {
            QuestionKey::contains_fixed_relative_day => noul { yes < 0.80 },
            QuestionKey::contains_relative_offset_in_digits => noul { yes < 0.80 },
            QuestionKey::contains_relative_offset_from_today_in_words => noul { yes > 0.80 },
        },
    },
    fixed_relative_day_and_digit_offset {
        state: json!({ "message": "Can we meet tomorrow or in 3 days?" }),
        expect: {
            QuestionKey::contains_fixed_relative_day => noul { yes > 0.80 },
            QuestionKey::contains_relative_offset_in_digits => noul { yes > 0.80 },
            QuestionKey::contains_relative_offset_from_today_in_words => noul { yes < 0.80 },
        },
    },
    fixed_relative_day_and_written_offset_chat {
        state: json!({
            "messages": [
                { "role": "user", "content": "Can we meet tomorrow?" },
                { "role": "assistant", "content": "When else could you meet?" },
                { "role": "user", "content": "I can also meet in two weeks." }
            ]
        }),
        expect: {
            QuestionKey::contains_fixed_relative_day => noul { yes > 0.80 },
            QuestionKey::contains_relative_offset_in_digits => noul { yes < 0.80 },
            QuestionKey::contains_relative_offset_from_today_in_words => noul { yes > 0.80 },
        },
    },
    digit_and_written_offsets_chat {
        state: json!({
            "messages": [
                { "role": "user", "content": "Can we meet in 3 days?" },
                { "role": "assistant", "content": "When else could you meet?" },
                { "role": "user", "content": "I can also meet in two weeks." }
            ]
        }),
        expect: {
            QuestionKey::contains_fixed_relative_day => noul { yes < 0.80 },
            QuestionKey::contains_relative_offset_in_digits => noul { yes > 0.80 },
            QuestionKey::contains_relative_offset_from_today_in_words => noul { yes > 0.80 },
        },
    },
    //positive numeric cases.
    standalone_numeric_date {
        state: json!({ "message": "12/11/2026" }),
        expect: {
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { no > 0.80 },
        },
    },
    numeric_appointment_date {
        state: json!({ "message": "Book me for 12/11/2026." }),
        expect: {
            QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { no > 0.80 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
    iso_numeric_appointment_date {
        state: json!({ "message": "Schedule the visit for 2026-11-12." }),
        expect: {
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
    compact_numeric_appointment_date {
        state: json!({ "message": "The appointment is on 12112026." }),
        expect: {
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
        },
    },
    numeric_day_and_month_only {
        state: json!({ "message": "Can we meet on 12/11?" }),
        expect: {
            QuestionKey::contains_full_absolute_numeric_date => noul { no > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { yes > 0.80 },
        },
    },
    // Date-shaped values used for something other than a date.
    registration_id {
        state: json!({ "message": "My registration ID is 12112026." }),
        expect: {
            QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { yes > 0.80 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
        },
    },
    phone_number {
        state: json!({ "message": "Call me at 12112026." }),
        expect: {
            QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { yes > 0.80 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
        },
    },
    phone_number_reply {
        state: json!({
            "messages": [
                { "role": "assistant", "content": "where is your phone number" },
                { "role": "user", "content": "11122006" }
            ]
        }),
        expect: {
            QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { yes > 0.80 },
        },
    },
    invoice_number {
        state: json!({ "message": "The invoice number is 12-11-2026." }),
        expect: {
            QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { yes > 0.80 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
        },
    },
    //mixed numeric cases that should return positive.
    appointment_and_registration_id {
        state: json!({ "message": "Book me for 12/11/2026; my registration ID is 12112026." }),
        expect: {
            QuestionKey::contains_date_like_reference_used_for_non_date_purpose => noul { yes > 0.80 },
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
    numeric_date_and_other_numbers {
        state: json!({ "message": "I need 2 appointments, preferably on 2026-11-12, and my case number is 7421." }),
        expect: {
            QuestionKey::contains_full_absolute_numeric_date => noul { yes > 0.80 },
            QuestionKey::contains_numeric_day_and_month => noul { no > 0.80 },
        },
    },
}
