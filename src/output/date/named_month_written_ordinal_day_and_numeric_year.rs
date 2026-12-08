use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::named_month_with_year::{YearForm, extract_complete};
use super::{Date, named_month_and_written_ordinal_day};
use crate::SelectDateExtractorsError;

pub(super) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Date>, SelectDateExtractorsError> {
    extract_complete(
        client,
        state,
        role,
        named_month_and_written_ordinal_day::candidates(state),
        YearForm::Numeric,
    )
    .await
}
