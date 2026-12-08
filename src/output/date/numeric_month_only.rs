use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::partial_date_candidates::{
    extract as extract_partial, numeric_candidates, numeric_month,
};
use crate::SelectDateExtractorsError;

pub(super) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<u8>, SelectDateExtractorsError> {
    extract_partial(
        client,
        state,
        role,
        "a numeric month with no day or year",
        numeric_candidates(state, numeric_month),
    )
    .await
}
