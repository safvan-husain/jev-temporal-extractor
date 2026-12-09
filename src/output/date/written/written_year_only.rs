use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::partial::extract as extract_partial;
use super::super::years::{YearForm, years};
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
        "a year written in words with no month or day",
        years(state, YearForm::Written),
    )
    .await
}
