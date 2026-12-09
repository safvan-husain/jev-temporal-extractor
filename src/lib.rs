mod output;
mod date_extraction_methods;
use std::{error::Error, fmt};
use serde_json::Value;
use typesafe_sdk::{RunQuestionsError, TypeSafeClient, define_questions};

pub use output::{
    Date, DateMatch, DateMatchKind, DateOccurrence, DatePartial, DateTime, DateTimeMatch,
    DateTimeMatchKind, DateTimePartial, Direction, Duration, ExtractTemporalExpression, InBetween,
    MonthDay, YearMonth,
};

/// The request or answer lookup failed while selecting date extractors.
#[derive(Debug)]
pub struct SelectDateExtractorsError(pub RunQuestionsError);

impl fmt::Display for SelectDateExtractorsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            RunQuestionsError::AnswerLookup(error) => {
                write!(f, "TypeSafe date extractor answer lookup failed: {error}")
            }
            RunQuestionsError::Request(error) => {
                write!(f, "TypeSafe date extractor request failed: {error}")
            }
        }
    }
}

impl Error for SelectDateExtractorsError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

pub async fn extract_temporal_info<T: ExtractTemporalExpression>(
    client: &TypeSafeClient,
    state: impl Into<Value>,
    role: &str,
) -> Result<Vec<T::Match>, SelectDateExtractorsError> {
    let state = state.into();
    T::extract(client, &state, role).await
}


/*
Notes:

I can't ask for the count to AI, like how many times distinctive date mentioned.
But I can ask is there mention of date other than this.

when there is too much date mentioned that will be a problem too, but let's discard that problem

when the input state is too much absolute dates dumber, it won't work.

if possible I want to figure out a loop that will resolve all the date into absolute.

maybe do regEx date extraction by asking jev contextual question to find out whether there is something like `patient ID 2026-12-08.` in the state, if no ambiguous things then we can extract using regEx,
when ambiguous found, use Jev to extract date or find out the exact ambiguous, then just remove that from regex extraction.

I could return both chosen and mentioned dates, also on each date how they have referred it, like mentioned absolute, relative, if relative how, ect... and even return accurate (likely) text of how they have mentioned it

This Friday:	Friday of the current week
Next Friday:	Friday of the following week, potentially ambiguous
 */
