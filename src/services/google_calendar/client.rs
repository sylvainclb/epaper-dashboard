use reqwest::Client;

use super::auth::{GoogleAuth, GoogleOAuthFlow};
use super::models::{CalendarListEntry, EventListResponse};
use super::{GoogleOAuthConfig, calendars, events};

pub struct GoogleCalendarClient {
    auth: GoogleAuth,
    http_client: Client,
}

impl GoogleCalendarClient {
    pub fn new(config: &GoogleOAuthConfig) -> anyhow::Result<Self> {
        let http_client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()?;

        Ok(Self {
            auth: GoogleAuth::new(config)?,
            http_client,
        })
    }

    pub fn create_auth_flow(&self, redirect_uri: &str) -> anyhow::Result<GoogleOAuthFlow> {
        self.auth.create_auth_flow(redirect_uri)
    }

    pub async fn exchange_code_for_token(
        &self,
        flow: GoogleOAuthFlow,
        code: &str,
    ) -> anyhow::Result<
        oauth2::StandardTokenResponse<oauth2::EmptyExtraTokenFields, oauth2::basic::BasicTokenType>,
    > {
        flow.exchange_code_for_token(&self.auth, &self.http_client, code)
            .await
    }

    pub async fn refresh_access_token(&self, refresh_token: &str) -> anyhow::Result<String> {
        self.auth
            .refresh_access_token(&self.http_client, refresh_token)
            .await
    }

    pub async fn get_calendar_by_name(
        &self,
        access_token: &str,
        calendar_name: &str,
    ) -> anyhow::Result<Option<CalendarListEntry>> {
        calendars::get_calendar_by_name(&self.http_client, access_token, calendar_name).await
    }

    pub async fn fetch_events(
        &self,
        access_token: &str,
        calendar_id: &str,
    ) -> anyhow::Result<EventListResponse> {
        events::fetch_events(&self.http_client, access_token, calendar_id).await
    }
}
