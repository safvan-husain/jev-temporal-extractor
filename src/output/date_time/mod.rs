use crate::output::date::{Date, MonthDay, YearMonth};
use crate::output::date_time::time::extract_time_for_date;
use crate::output::{Direction, Duration, ExtractTemporalExpression};
use crate::{DateMatch, DateMatchKind, DateOccurrence, DatePartial, SelectDateExtractorsError};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use typesafe_sdk::{TypeSafeClient, define_questions, live_typesafe_cases};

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

/// An extracted date or time and its contributing source spans.
pub struct DateTimeMatch {
    pub value: DateTimeMatchKind,
    pub occurrence: Vec<DateOccurrence>,
}

pub enum DateTimeMatchKind {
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
        use DateTimeMatchKind::Partial;

        let DateMatch { value, occurrence } = date;
        let value = match value {
            DateMatchKind::Complete(date) => Partial(DateTimePartial::Date(date)),
            DateMatchKind::Partial(DatePartial::Day(day)) => Partial(DateTimePartial::Day(day)),
            DateMatchKind::Partial(DatePartial::Year(year)) => Partial(DateTimePartial::Year(year)),
            DateMatchKind::Partial(DatePartial::Month(month)) => {
                Partial(DateTimePartial::Month(month))
            }
            DateMatchKind::Partial(DatePartial::YearMonth(YearMonth { year, month })) => {
                Partial(DateTimePartial::MonthYear { year, month })
            }
            DateMatchKind::Partial(DatePartial::MonthDay(MonthDay { month, day })) => {
                return vec![
                    Self {
                        value: Partial(DateTimePartial::Month(month)),
                        occurrence: occurrence.clone(),
                    },
                    Self {
                        value: Partial(DateTimePartial::Day(day)),
                        occurrence,
                    },
                ];
            }
            DateMatchKind::EventAnchored {
                event,
                duration,
                direction,
            } => DateTimeMatchKind::EventAnchored {
                event,
                duration,
                direction,
            },
        };
        vec![Self { value, occurrence }]
    }
}

impl ExtractTemporalExpression for DateTime {
    type Match = DateTimeMatch;
    async fn extract(
        client: &TypeSafeClient,
        state: &Value,
        role: &str,
    ) -> Result<Vec<Self::Match>, SelectDateExtractorsError> {
        let QuestionAnswers {
            contains_date,
            contains_time,
        } = run_questions(client, state.clone(), role.into())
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

#[cfg(test)]
mod tests {
    use super::*;

    fn occurrence(before: &str, matched: &str, after: &str, pointer: &str) -> DateOccurrence {
        DateOccurrence {
            json_pointer: pointer.to_owned(),
            byte_offset: before.len(),
            sentence: [before, matched, after].concat(),
            text_before: before.to_owned(),
            matched_text: matched.to_owned(),
            text_after: after.to_owned(),
        }
    }

    #[test]
    fn retains_date_occurrences_from_separate_turns() {
        let occurrence = vec![
            occurrence("Book it on ", "the fifteenth of December", ".", "/turns/0"),
            occurrence("", "2026", ", please.", "/turns/2"),
        ];
        let results = DateTimeMatch::from_date_match(DateMatch {
            value: DateMatchKind::Complete(Date {
                year: 2026,
                month: 12,
                day: 15,
            }),
            occurrence: occurrence.clone(),
        });

        assert_eq!(results.len(), 1);
        assert!(matches!(
            results[0].value,
            DateTimeMatchKind::Partial(DateTimePartial::Date(Date {
                year: 2026,
                month: 12,
                day: 15
            }))
        ));
        assert_eq!(results[0].occurrence, occurrence);
    }

    #[test]
    fn retains_occurrence_when_month_and_day_become_separate_partials() {
        let occurrence = vec![occurrence("Book it on ", "December 15", ".", "/message")];
        let results = DateTimeMatch::from_date_match(DateMatch {
            value: DateMatchKind::Partial(DatePartial::MonthDay(MonthDay { month: 12, day: 15 })),
            occurrence: occurrence.clone(),
        });

        assert_eq!(results.len(), 2);
        assert!(matches!(
            results[0].value,
            DateTimeMatchKind::Partial(DateTimePartial::Month(12))
        ));
        assert!(matches!(
            results[1].value,
            DateTimeMatchKind::Partial(DateTimePartial::Day(15))
        ));
        assert_eq!(results[0].occurrence, occurrence);
        assert_eq!(results[1].occurrence, occurrence);
    }
}
