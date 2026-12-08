use crate::{DateMatch, DatePartial, SelectDateExtractorsError};
use crate::output::date::{Date, MonthDay, YearMonth};
use crate::output::{Direction, Duration, ExtractTemporalExpression};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use typesafe_sdk::{TypeSafeClient, define_questions, live_typesafe_cases};
use crate::output::date_time::time::extract_time_for_date;

mod time;

pub struct DateTime {
    pub date: Date,
    pub hour: u8,
    pub minute: u8,
}

pub enum DateTimePartial {
    Date(Date),
    MonthYear { year: u16, month: u8 },
    Year(u16),
    Month(u8),
    Day(u8),
    Time { hour: u8, minute: u8 },
    Hour(u8),
    Minute(u8),
}

pub enum DateTimeMatch {
    Complete(DateTime),
    Partial(DateTimePartial),
    EventAnchored {
        event: String,
        duration: Option<Duration>,
        direction: Direction,
    },
}

impl DateTimeMatch {
    fn from_date_match(date: DateMatch) -> Vec<Self> {
        match date {
            DateMatch::Complete(date) => vec![Self::Partial(DateTimePartial::Date(date))],
            DateMatch::Partial(DatePartial::Day(day)) => {
                vec![Self::Partial(DateTimePartial::Day(day))]
            }
            DateMatch::Partial(DatePartial::Year(year)) => {
                vec![Self::Partial(DateTimePartial::Year(year))]
            }
            DateMatch::Partial(DatePartial::Month(month)) => {
                vec![Self::Partial(DateTimePartial::Month(month))]
            }
            DateMatch::Partial(DatePartial::YearMonth(YearMonth { year, month })) => {
                vec![Self::Partial(DateTimePartial::MonthYear { year, month })]
            }
            DateMatch::Partial(DatePartial::MonthDay(MonthDay { month, day })) => vec![
                Self::Partial(DateTimePartial::Month(month)),
                Self::Partial(DateTimePartial::Day(day)),
            ],
            DateMatch::EventAnchored {
                event,
                duration,
                direction,
            } => vec![Self::EventAnchored {
                event,
                duration,
                direction,
            }],
        }
    }
}

impl ExtractTemporalExpression for DateTime {
    type Match = DateTimeMatch;
    async fn extract(
        client: &TypeSafeClient,
        state: &Value,
        role: &str,
    ) -> Result<Vec<Self::Match>, SelectDateExtractorsError> {
        let QuestionAnswers { contains_date, contains_time } = run_questions(client, state.clone(), role.into())
            .await
            .map_err(SelectDateExtractorsError)?;
        let dates: Vec<DateMatch> = if contains_date {
            Date::extract(client, state, role).await?
        } else {
            vec![]
        };
        if contains_time {
            let mut datetime_matches: Vec<DateTimeMatch> = vec![];
            for date in dates {
                datetime_matches.extend(extract_time_for_date(
                    client,
                    state.clone(),
                    date,
                    role.to_string(),
                ));
            }
            Ok(datetime_matches)
        } else {
            let datetime_matches = dates
                .into_iter()
                .flat_map(DateTimeMatch::from_date_match)
                .collect();
            Ok(datetime_matches)
        }

    }
}

define_questions!(
    input: role: String;
    
    contains_date: noul {
        instructions: "Does the text contain a complete date and time or multiple of them?",
        criteria: {
            yes: "A date and a specific time are both present",
            no: "The date or time is missing",
        },
         handle: |answer| -> bool { answer.is_true(0.7) },
    },
    contains_time: noul {
        instructions: "Does the text contain a complete date and time or multiple of them?",
        criteria: {
            yes: "A date and a specific time are both present",
            no: "The date or time is missing",
        },
        handle: |answer| -> bool { answer.is_true(0.7) },
    },
);

live_typesafe_cases!(
    complete_date_and_time {
        state: json!({ "message": "Schedule it for November 12, 2026 at 3:30 PM." }),
        input: "a user scheduling an appointment".to_string(),
        expect: {
            QuestionKey::contains_date => noul { yes > 0.80 },
        },
    },
);
