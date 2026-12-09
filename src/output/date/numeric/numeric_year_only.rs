use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::partial::extract as extract_partial;
use super::candidates::{numeric_candidates, numeric_year};
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<u16>>, SelectDateExtractorsError> {
    extract_partial(
        client,
        state,
        role,
        "a numeric year with no month or day",
        numeric_candidates(state, numeric_year),
    )
    .await
}
