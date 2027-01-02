use anyhow::Result;
use reqwest::Client;

use super::models::{CalendarListEntry, CalendarListResponse};

const CALENDAR_LIST_URL: &str = "https://www.googleapis.com/calendar/v3/users/me/calendarList";

async fn fetch_calendars(client: &Client, access_token: &str) -> Result<CalendarListResponse> {
    let response = client
        .get(CALENDAR_LIST_URL)
        .bearer_auth(access_token)
        .query(&[("maxResults", "250")])
        .send()
        .await?
        .error_for_status()?;

    Ok(response.json().await?)
}

pub async fn get_calendar_by_name(
    client: &Client,
    access_token: &str,
    calendar_name: &str,
) -> Result<Option<CalendarListEntry>> {
    let calendars = fetch_calendars(client, access_token).await?;

    let matching_calendar = calendars
        .items
        .iter()
        .find(|calendar| calendar.summary.as_deref() == Some(calendar_name))
        .cloned();

    Ok(matching_calendar)
}
