use serde_json::{Value, json};

use super::{DateMatch, DateMatchKind, DatePartial};

/// The exact text and containing sentence for one component of a date match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DateOccurrence {
    /// JSON Pointer to the source field. An empty pointer identifies the root.
    pub json_pointer: String,
    /// The UTF-8 byte offset of matched_text within the source field.
    pub byte_offset: usize,
    pub sentence: String,
    pub text_before: String,
    pub matched_text: String,
    pub text_after: String,
}

pub(super) struct SourceSpan {
    pub(super) json_pointer: String,
    pub(super) text_before: String,
    pub(super) matched_text: String,
    pub(super) text_after: String,
}

impl SourceSpan {
    pub(super) fn new(pointer: &str, text: &str, start: usize, end: usize) -> Self {
        Self {
            json_pointer: pointer.to_owned(),
            text_before: text[..start].to_owned(),
            matched_text: text[start..end].to_owned(),
            text_after: text[end..].to_owned(),
        }
    }

    // Jev still sees the whole source field for disambiguation between mentions.
    pub(super) fn jev_location(&self, include_markers: bool) -> Value {
        let mut location = json!({
            "json_pointer": self.json_pointer,
            "text_before": self.text_before,
            "candidate": self.matched_text,
            "text_after": self.text_after,
        });
        if include_markers {
            location["marked_text"] = format!(
                "{}[[{}]]{}",
                self.text_before, self.matched_text, self.text_after
            )
            .into();
        }
        location
    }

    fn occurrence(&self) -> DateOccurrence {
        let text = [&*self.text_before, &*self.matched_text, &*self.text_after].concat();
        let start = self.text_before.len();
        let end = start + self.matched_text.len();
        let mut sentence_start = 0;
        let mut sentence_end = text.len();
        for (index, character) in text.char_indices() {
            if (start..end).contains(&index) {
                continue;
            }
            if let Some(boundary) = sentence_boundary(&text, index, character) {
                if boundary <= start {
                    sentence_start = boundary;
                } else if boundary >= end {
                    sentence_end = boundary;
                    break;
                }
            }
        }

        let before = text[sentence_start..start].trim_start();
        let after = text[end..sentence_end].trim_end();
        DateOccurrence {
            json_pointer: self.json_pointer.clone(),
            byte_offset: start,
            sentence: [before, &self.matched_text, after].concat(),
            text_before: before.to_owned(),
            matched_text: self.matched_text.clone(),
            text_after: after.to_owned(),
        }
    }
}

fn sentence_boundary(text: &str, index: usize, character: char) -> Option<usize> {
    if character == '\n' {
        return Some(index + 1);
    }
    if !matches!(character, '.' | '!' | '?') {
        return None;
    }
    let after = &text[index + 1..];
    let rest = after.trim_start_matches(['.', '!', '?', '"', '\'', '”', '’', ')', ']']);
    if rest.starts_with(|next: char| !next.is_whitespace()) {
        return None;
    }
    if character == '.' && rest.len() == after.len() && period_is_abbreviation(&text[..index], rest)
    {
        return None;
    }
    Some(text.len() - rest.len())
}

fn period_is_abbreviation(before: &str, after: &str) -> bool {
    let Some(next) = after.trim_start().chars().next() else {
        return false;
    };
    let word = before
        .rsplit(|character: char| !(character.is_alphabetic() || character == '.'))
        .next()
        .unwrap_or_default();
    let word = word.trim_start_matches('.').to_ascii_lowercase();
    match word.as_str() {
        "dr" | "mr" | "mrs" | "ms" | "prof" | "st" | "e.g" | "i.e" => true,
        "jan" | "feb" | "mar" | "apr" | "jun" | "jul" | "aug" | "sep" | "sept" | "oct" | "nov"
        | "dec" | "a.m" | "p.m" => next.is_ascii_digit() || next.is_lowercase(),
        _ => word.len() == 1 && word.as_bytes()[0].is_ascii_alphabetic() && next.is_uppercase(),
    }
}

pub(super) struct Located<T> {
    value: T,
    occurrence: Vec<DateOccurrence>,
}

impl<T> Located<T> {
    pub(super) fn new<const N: usize>(value: T, sources: [&SourceSpan; N]) -> Self {
        Self {
            value,
            occurrence: sources.iter().map(|source| source.occurrence()).collect(),
        }
    }

    pub(super) fn into_partial_match(self, partial: impl FnOnce(T) -> DatePartial) -> DateMatch {
        self.into_date_match(|value| DateMatchKind::Partial(partial(value)))
    }

    pub(super) fn into_date_match(self, kind: impl FnOnce(T) -> DateMatchKind) -> DateMatch {
        DateMatch {
            value: kind(self.value),
            occurrence: self.occurrence,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(text: &str, matched: &str, pointer: &str) -> SourceSpan {
        let start = text.find(matched).unwrap();
        SourceSpan::new(pointer, text, start, start + matched.len())
    }

    #[test]
    fn returns_the_containing_sentence_with_exact_match_and_context() {
        let text = "Merci! Ask Dr. Rao for Dec. 15, 2026 at 10 a.m. Next item.";
        let source = span(text, "Dec. 15, 2026", "/message");
        let result = source.occurrence();

        assert_eq!(result.sentence, "Ask Dr. Rao for Dec. 15, 2026 at 10 a.m.");
        assert_eq!(result.text_before, "Ask Dr. Rao for ");
        assert_eq!(result.matched_text, "Dec. 15, 2026");
        assert_eq!(result.text_after, " at 10 a.m.");
        assert_eq!(result.byte_offset, text.find("Dec.").unwrap());
        assert_eq!(
            source.jev_location(true)["text_before"],
            "Merci! Ask Dr. Rao for "
        );
    }

    #[test]
    fn preserves_both_turns_when_building_a_match() {
        let month = span("Try December. I can wait.", "December", "/turns/0");
        let year = span("2026, please.", "2026", "/turns/2");
        let result = Located::new(
            super::super::YearMonth {
                year: 2026,
                month: 12,
            },
            [&month, &year],
        )
        .into_partial_match(DatePartial::YearMonth);

        assert!(matches!(
            result.value,
            DateMatchKind::Partial(DatePartial::YearMonth(_))
        ));
        assert_eq!(result.occurrence[0].sentence, "Try December.");
        assert_eq!(result.occurrence[0].json_pointer, "/turns/0");
        assert_eq!(result.occurrence[1].sentence, "2026, please.");
        assert_eq!(result.occurrence[1].json_pointer, "/turns/2");
    }
}
