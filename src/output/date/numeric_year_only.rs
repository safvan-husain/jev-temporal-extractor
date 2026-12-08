use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::partial_date_candidates::{
    extract as extract_partial, numeric_candidates, numeric_year,
};
use crate::SelectDateExtractorsError;

pub(super) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<u16>, SelectDateExtractorsError> {
    extract_partial(
        client,
        state,
        role,
        "a numeric year with no month or day",
        numeric_candidates(state, numeric_year),
    )
    .await
}
