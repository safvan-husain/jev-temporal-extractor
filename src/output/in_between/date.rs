use crate::SelectDateExtractorsError;
use crate::output::ExtractTemporalExpression;
use crate::output::date::{Date};
use crate::output::in_between::InBetween;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

impl ExtractTemporalExpression for InBetween<Date> {
    type Match = InBetween<Date>;

    async fn extract(
        client: &TypeSafeClient,
        state: &Value,
        role: &str,
    ) -> Result<Vec<Self::Match>, SelectDateExtractorsError> {
        todo!()
    }
}