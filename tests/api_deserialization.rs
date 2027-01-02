use epaper_dashboard::services::google_calendar::models::{
    CalendarListResponse, EventListResponse,
};

#[test]
fn deserializes_calendar_api_field_names_and_optional_event_times() {
    let value: EventListResponse = serde_json::from_str(r#"{
        "items": [{
            "id": "evt-1", "summary": "Lunch", "description": "Team",
            "location": "Cafe", "start": {"dateTime": "2027-01-02T12:00:00+01:00", "timeZone": "Europe/Paris"},
            "end": {"date": "2027-01-02"}
        }], "nextPageToken": "next"
    }"#).unwrap();
    assert_eq!(value.next_page_token.as_deref(), Some("next"));
    assert_eq!(value.items[0].id, "evt-1");
    assert_eq!(value.items[0].summary.as_deref(), Some("Lunch"));
    assert_eq!(
        value.items[0].start.as_ref().unwrap().date_time.as_deref(),
        Some("2027-01-02T12:00:00+01:00")
    );
    assert_eq!(
        value.items[0].start.as_ref().unwrap().time_zone.as_deref(),
        Some("Europe/Paris")
    );
    assert_eq!(
        value.items[0].end.as_ref().unwrap().date.as_deref(),
        Some("2027-01-02")
    );
}

#[test]
fn missing_items_defaults_to_empty_list() {
    let calendars: CalendarListResponse = serde_json::from_str("{}").unwrap();
    let events: EventListResponse = serde_json::from_str("{}").unwrap();
    assert!(calendars.items.is_empty());
    assert!(events.items.is_empty());
    assert_eq!(events.next_page_token, None);
}
