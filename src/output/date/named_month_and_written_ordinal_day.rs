use super::MonthDay;
use crate::SelectDateExtractorsError;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

pub(super) async fn extract(
    _client: &TypeSafeClient,
    _state: &Value,
    _role: &str,
) -> Result<Vec<MonthDay>, SelectDateExtractorsError> {
    Ok(Vec::new())
}
