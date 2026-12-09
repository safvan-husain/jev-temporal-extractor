use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::Date;
use super::super::years::YearForm;
use super::named_month_and_written_ordinal_day;
use super::named_month_with_year::extract_complete;
use crate::SelectDateExtractorsError;

pub(in crate::output::date) async fn extract(
    client: &TypeSafeClient,
    state: &Value,
    role: &str,
) -> Result<Vec<Located<Date>>, SelectDateExtractorsError> {
    extract_complete(
        client,
        state,
        role,
        named_month_and_written_ordinal_day::candidates(state),
        YearForm::Numeric,
    )
    .await
}
