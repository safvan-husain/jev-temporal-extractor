mod date_time;
mod date;

pub struct InBetween<Start, End = Start> {
    pub start: Start,
    pub end: End,
}