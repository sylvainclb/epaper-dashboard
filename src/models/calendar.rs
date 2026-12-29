pub struct Calendar {
    events: List<CalendarEvent>,
}

pub struct CalendarEvent {
    title: String,
    start_time: DateTime<Utc>,
    end_time: DateTime<Utc>,
    location: Option<String>,
    description: Option<String>,
    offset: Option<FixedOffset>,
}