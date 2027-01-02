use chrono::{DateTime, FixedOffset, NaiveDate};

#[derive(Debug)]
pub struct Calendar {
    pub name: String,
    pub events: Vec<CalendarEvent>,
}

#[derive(Debug)]
pub struct CalendarEvent {
    pub title: String,
    pub start: EventTime,
    pub end: EventTime,
    pub location: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug)]
pub enum EventTime {
    DateTime(DateTime<FixedOffset>),
    Date(NaiveDate),
}
