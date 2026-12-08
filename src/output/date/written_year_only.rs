use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::named_month_with_year::{YearForm, years};
use super::partial_date_candidates::extract as extract_partial;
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
        "a year written in words with no month or day",
        years(state, YearForm::Written),
    )
    .await
}
