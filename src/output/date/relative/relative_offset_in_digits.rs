use super::super::DateMatch;
use crate::SelectDateExtractorsError;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

pub(in crate::output::date) async fn extract(
    _client: &TypeSafeClient,
    _state: &Value,
    _role: &str,
) -> Result<Vec<DateMatch>, SelectDateExtractorsError> {
    Ok(Vec::new())
}
