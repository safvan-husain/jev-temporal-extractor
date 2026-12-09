use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::partial::extract as extract_partial;
use super::candidates::{numeric_candidates, numeric_month};
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<u8>>, SelectDateExtractorsError> {
    extract_partial(
        client,
        state,
        role,
        "a numeric month with no day or year",
        numeric_candidates(state, numeric_month),
    )
    .await
}
