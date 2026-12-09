use serde_json::Value;
use typesafe_sdk::TypeSafeClient;
use crate::SelectDateExtractorsError;

mod date;
mod date_time;
mod in_between;

pub use date::{Date, DateMatch, DateMatchKind, DateOccurrence, DatePartial, MonthDay, YearMonth};
pub use date_time::{DateTime, DateTimeMatch, DateTimeMatchKind, DateTimePartial};
pub use in_between::InBetween;

pub trait ExtractTemporalExpression {
    type Match;
    async fn extract(client: &TypeSafeClient, state: &Value, role: &str) -> Result<Vec<Self::Match>, SelectDateExtractorsError>;
}

pub enum Direction {
    Forward,
    Backward,
}

pub enum Duration {
    Years(u32),
    Months(u32),
    Weeks(u32),
    Days(u32),
    Hours(u32),
    Minutes(u32),
}
