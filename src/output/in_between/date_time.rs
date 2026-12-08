use crate::SelectDateExtractorsError;
use crate::output::ExtractTemporalExpression;
use crate::output::date_time::DateTime;
use crate::output::in_between::InBetween;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

impl ExtractTemporalExpression for InBetween<DateTime> {
    type Match = InBetween<DateTime>;

    async fn extract(
        client: &TypeSafeClient,
        state: &Value,
        role: &str,
    ) -> Result<Vec<Self::Match>, SelectDateExtractorsError> {
        todo!()
    }
}
