const ORDINAL_DAYS: [&str; 31] = [
    "first",
    "second",
    "third",
    "fourth",
    "fifth",
    "sixth",
    "seventh",
    "eighth",
    "ninth",
    "tenth",
    "eleventh",
    "twelfth",
    "thirteenth",
    "fourteenth",
    "fifteenth",
    "sixteenth",
    "seventeenth",
    "eighteenth",
    "nineteenth",
    "twentieth",
    "twenty-first",
    "twenty-second",
    "twenty-third",
    "twenty-fourth",
    "twenty-fifth",
    "twenty-sixth",
    "twenty-seventh",
    "twenty-eighth",
    "twenty-ninth",
    "thirtieth",
    "thirty-first",
];

pub(in crate::output::date) fn ordinal_day_pattern() -> String {
    ORDINAL_DAYS
        .iter()
        .rev()
        .map(|ordinal| ordinal.replace('-', r"(?:-|\s+)"))
        .collect::<Vec<_>>()
        .join("|")
}

pub(in crate::output::date) fn parse_ordinal_day(day: &str) -> Option<u8> {
    let normalized_day = day
        .to_ascii_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("-");
    ORDINAL_DAYS
        .iter()
        .position(|ordinal| *ordinal == normalized_day)
        .map(|index| index as u8 + 1)
}
