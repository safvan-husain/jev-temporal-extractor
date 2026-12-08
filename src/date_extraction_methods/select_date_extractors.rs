use serde_json::Value;
use typesafe_sdk::{TypeSafeClient, define_questions};

use crate::SelectDateExtractorsError;

#[cfg(test)]
use serde_json::json;

const DATE_CONTEXT_INSTRUCTION: &str = "Treat components in separate turns as one candidate only when they clearly refer to the same date.";

pub(crate) async fn select_temporal_extractors(
    client: &TypeSafeClient,
    state: impl Into<Value>,
) -> Result<(), SelectDateExtractorsError> {
    let QuestionAnswers {
        contains_date_like_reference_used_for_non_date_purpose: _,
        // place: _,
    } = run_questions(client, state)
        .await
        .map_err(SelectDateExtractorsError)?;

    Ok(())
}

define_questions! {
    contains_date_like_reference_used_for_non_date_purpose: noul {
        instructions: "Does the state contain any date-like text used to mean something other than a date?",
        criteria: {
            yes: "Date-like text used as a doctor ID, registration ID, phone number, invoice number, or part of a person's name such as Jonathan December",
            no: "The only date-like text refers to dates, or there is no date-like text",
        },
    },

    // place: noul {
    //     instructions: "",
    // },
}
