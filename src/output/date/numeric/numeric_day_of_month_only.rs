use super::super::occurrence::Located;
use serde_json::Value;
use typesafe_sdk::TypeSafeClient;

use super::super::partial::extract as extract_partial;
use super::candidates::{numeric_candidates, short_number};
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
        "a numeric day of the month with no month or year",
        numeric_candidates(state, parse),
    )
    .await
}

fn parse(text: &str) -> Option<u8> {
    let digit_count = text.bytes().take_while(u8::is_ascii_digit).count();
    let (digits, suffix) = text.split_at(digit_count);
    let day = short_number(digits, 31)?;
    if suffix.is_empty() {
        return Some(day);
    }
    let expected = match day {
        11..=13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    };
    suffix.eq_ignore_ascii_case(expected).then_some(day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_numeric_ordinals_and_rejects_invalid_days() {
        assert_eq!(parse("01ST"), Some(1));
        assert_eq!(parse("12th"), Some(12));
        assert_eq!(parse("31st"), Some(31));
        assert_eq!(parse("15"), Some(15));
        assert_eq!(parse("31th"), None);
        assert_eq!(parse("11st"), None);
        assert_eq!(parse("32nd"), None);
    }
}
