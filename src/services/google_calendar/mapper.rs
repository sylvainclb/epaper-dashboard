use anyhow::{Context, bail};
use chrono::{DateTime, FixedOffset, NaiveDate};

use crate::models::calendar::{Calendar, CalendarEvent, EventTime};

use super::models::{CalendarEventResource, EventDateTime};

pub fn map_calendar(
    name: impl Into<String>,
    events: Vec<CalendarEventResource>,
) -> anyhow::Result<Calendar> {
    let events = events
        .into_iter()
        .map(map_event)
        .collect::<anyhow::Result<Vec<_>>>()?;

    Ok(Calendar {
        name: name.into(),
        events,
    })
}

fn map_event(event: CalendarEventResource) -> anyhow::Result<CalendarEvent> {
    let title = event.summary.unwrap_or_else(|| "(sans titre)".to_string());
    let start = event
        .start
        .context("Google Calendar event is missing its start time")
        .and_then(parse_event_time)?;
    let end = event
        .end
        .context("Google Calendar event is missing its end time")
        .and_then(parse_event_time)?;

    Ok(CalendarEvent {
        title,
        start,
        end,
        location: event.location,
        description: event.description,
    })
}

fn parse_event_time(value: EventDateTime) -> anyhow::Result<EventTime> {
    if let Some(date_time) = value.date_time {
        let parsed = DateTime::<FixedOffset>::parse_from_rfc3339(&date_time)
            .with_context(|| format!("Invalid Google Calendar dateTime: {date_time}"))?;
        return Ok(EventTime::DateTime(parsed));
    }

    if let Some(date) = value.date {
        let parsed = NaiveDate::parse_from_str(&date, "%Y-%m-%d")
            .with_context(|| format!("Invalid Google Calendar date: {date}"))?;
        return Ok(EventTime::Date(parsed));
    }

    bail!("Google Calendar event time has neither dateTime nor date")
}
