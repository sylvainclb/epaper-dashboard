use anyhow::Result;
use reqwest::Client;

use super::models::EventListResponse;

pub async fn fetch_events(
    client: &Client,
    access_token: &str,
    calendar_id: &str,
) -> Result<EventListResponse> {
    let url = format!(
        "https://www.googleapis.com/calendar/v3/calendars/{}/events",
        calendar_id
    );

    let time_min = chrono::Utc::now().to_rfc3339();

    let response = client
        .get(&url)
        .bearer_auth(access_token)
        .query(&[
            ("maxResults", "20"),
            ("singleEvents", "true"),
            ("orderBy", "startTime"),
            ("timeMin", time_min.as_str()),
        ])
        .send()
        .await?
        .error_for_status()?;

    Ok(response.json().await?)
}
