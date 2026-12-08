use serde_json::Value;
use typesafe_sdk::TypeSafeClient;
use crate::{DateMatch, DateTimeMatch};

pub fn extract_time_for_date(client: &TypeSafeClient, state: impl Into<Value>, date: DateMatch, role: String) -> Vec<DateTimeMatch> {
    todo!()
}