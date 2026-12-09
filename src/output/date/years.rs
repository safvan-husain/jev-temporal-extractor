use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::candidates::{Candidate, collect};

pub(super) enum YearForm {
    Numeric,
    Written,
    NumericOrWritten,
}

pub(super) fn years(state: &Value, form: YearForm) -> Vec<Candidate<u16>> {
    static NUMERIC: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b[0-9]{4}\b").expect("valid numeric year regex"));
    static WRITTEN: LazyLock<Regex> = LazyLock::new(|| {
        let unit = "one|two|three|four|five|six|seven|eight|nine";
        let teen =
            "ten|eleven|twelve|thirteen|fourteen|fifteen|sixteen|seventeen|eighteen|nineteen";
        let tens = "twent[yi]|twnti|thirty|forty|fifty|sixty|seventy|eighty|ninety";
        let separator = r"(?:\s+|-)";
        let two_digits = format!(r"(?:(?:{tens})(?:{separator}(?:{unit}))?|{teen})");
        let split_tail = format!(r"(?:{two_digits}|(?:oh|zero){separator}(?:{unit}))");
        let tail = format!(r"(?:{split_tail}|{unit})");
        let hundreds = format!(r"(?:{unit})\s+hundred(?:\s+(?:and\s+)?{tail})?");
        Regex::new(&format!(
            r"(?ix)\b(?:
                (?:{unit})\s+thousand(?:\s+(?:and\s+)?(?:{hundreds}|{tail}))?
                |
                {two_digits}{separator}(?:hundred(?:\s+(?:and\s+)?{tail})?|{split_tail})
            )\b"
        ))
        .expect("valid written year regex")
    });

    let mut candidates = Vec::new();
    if matches!(form, YearForm::Numeric | YearForm::NumericOrWritten) {
        candidates.extend(collect(state, &NUMERIC, |captures| {
            let value = captures[0].parse().ok()?;
            (value != 0).then_some(value)
        }));
    }
    if matches!(form, YearForm::Written | YearForm::NumericOrWritten) {
        candidates.extend(collect(state, &WRITTEN, |captures| {
            parse_written_year(&captures[0])
        }));
    }
    candidates
}

fn parse_written_year(text: &str) -> Option<u16> {
    let text = text.to_ascii_lowercase();
    let words: Vec<_> = text
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|word| !word.is_empty() && *word != "and")
        .collect();
    match words.split_first()? {
        (thousands, ["thousand", rest @ ..]) => {
            Some(1000 * number_word(thousands)? + parse_hundreds(rest)?)
        }
        _ => {
            // In a split year such as "twenty twenty-six", the first number is the century.
            let century_len = match words.as_slice() {
                [tens, unit, _, ..]
                    if number_word(tens)? >= 20
                        && number_word(unit).is_some_and(|value| (1..=9).contains(&value)) =>
                {
                    2
                }
                _ => 1,
            };
            let (century, rest) = words.split_at(century_len);
            let rest = rest.strip_prefix(&["hundred"]).unwrap_or(rest);
            Some(100 * parse_two_digits(century)? + parse_two_digits(rest)?)
        }
    }
}

fn parse_hundreds(words: &[&str]) -> Option<u16> {
    match words {
        [hundreds, "hundred", rest @ ..] => {
            Some(100 * number_word(hundreds)? + parse_two_digits(rest)?)
        }
        _ => parse_two_digits(words),
    }
}

fn parse_two_digits(words: &[&str]) -> Option<u16> {
    match words {
        [] => Some(0),
        [first] => number_word(first),
        [first, second] => Some(number_word(first)? + number_word(second)?),
        _ => None,
    }
}

fn number_word(word: &str) -> Option<u16> {
    const SMALL: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 8] = [
        "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];
    match word {
        "oh" => Some(0),
        "twenti" | "twnti" => Some(20),
        _ => SMALL
            .iter()
            .position(|&value| word == value)
            .map(|index| index as u16)
            .or_else(|| {
                TENS.iter()
                    .position(|&value| word == value)
                    .map(|index| (index as u16 + 2) * 10)
            }),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn reads_written_years_and_preserves_their_locations() {
        let state = json!({"messages": [
            "nineteen ninety-nine; twenty oh six; twenty twenty-six; two thousand",
            "two thousand and six; two thousand one hundred and eight; twenti twnti six",
            "twenty-one twenty-five; nineteen hundred and two; 2026; 0000"
        ]});
        let candidates = years(&state, YearForm::Written);
        assert_eq!(
            candidates.iter().map(|year| year.value).collect::<Vec<_>>(),
            [1999, 2006, 2026, 2000, 2006, 2108, 2026, 2125, 1902],
        );
        assert_eq!(candidates[6].location["json_pointer"], "/messages/1");
        assert_eq!(candidates[6].location["candidate"], "twenti twnti six");
    }
}
