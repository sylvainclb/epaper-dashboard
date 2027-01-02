use epaper_dashboard::{
    models::calendar::EventTime,
    services::google_calendar::{
        mapper::map_calendar,
        models::{CalendarEventResource, EventDateTime},
    },
};

fn event(start: Option<EventDateTime>, end: Option<EventDateTime>) -> CalendarEventResource {
    CalendarEventResource {
        id: "event-1".into(),
        summary: Some("Review".into()),
        description: Some("Agenda".into()),
        location: Some("Room 2".into()),
        start,
        end,
    }
}
fn date_time(value: &str) -> EventDateTime {
    EventDateTime {
        date_time: Some(value.into()),
        date: None,
        time_zone: None,
    }
}
fn date(value: &str) -> EventDateTime {
    EventDateTime {
        date_time: None,
        date: Some(value.into()),
        time_zone: None,
    }
}

#[test]
fn maps_timed_event_and_optional_fields() {
    let calendar = map_calendar(
        "Work",
        vec![event(
            Some(date_time("2027-01-02T09:30:00+01:00")),
            Some(date_time("2027-01-02T10:00:00+01:00")),
        )],
    )
    .unwrap();
    assert_eq!(calendar.name, "Work");
    assert_eq!(calendar.events.len(), 1);
    let item = &calendar.events[0];
    assert_eq!(item.title, "Review");
    assert_eq!(item.location.as_deref(), Some("Room 2"));
    assert_eq!(item.description.as_deref(), Some("Agenda"));
    assert!(
        matches!(&item.start, EventTime::DateTime(value) if value.to_rfc3339() == "2027-01-02T09:30:00+01:00")
    );
    assert!(
        matches!(&item.end, EventTime::DateTime(value) if value.to_rfc3339() == "2027-01-02T10:00:00+01:00")
    );
}

#[test]
fn maps_all_day_event_and_missing_title() {
    let mut item = event(Some(date("2027-01-02")), Some(date("2027-01-03")));
    item.summary = None;
    let calendar = map_calendar("Work", vec![item]).unwrap();
    assert_eq!(calendar.events[0].title, "(sans titre)");
    assert!(
        matches!(&calendar.events[0].start, EventTime::Date(value) if value.to_string() == "2027-01-02")
    );
    assert!(
        matches!(&calendar.events[0].end, EventTime::Date(value) if value.to_string() == "2027-01-03")
    );
}

#[test]
fn rejects_missing_or_invalid_event_times() {
    assert!(map_calendar("Work", vec![event(None, Some(date("2027-01-03")))]).is_err());
    assert!(map_calendar("Work", vec![event(Some(date("2027-01-02")), None)]).is_err());
    assert!(
        map_calendar(
            "Work",
            vec![event(Some(date("invalid")), Some(date("2027-01-03")))]
        )
        .is_err()
    );
    let invalid = EventDateTime {
        date_time: None,
        date: None,
        time_zone: None,
    };
    assert!(map_calendar("Work", vec![event(Some(invalid), Some(date("2027-01-03")))]).is_err());
}
