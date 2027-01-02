use oauth2::TokenResponse;

use crate::config::AppConfig;
use crate::constants::APP_CONFIG_PATH;
use crate::services::google_calendar::{self, callback, client::GoogleCalendarClient};

pub async fn init() -> anyhow::Result<()> {
    let config = AppConfig::load(APP_CONFIG_PATH)?;
    let credentials = google_calendar::load_config(&config.google_calendar.oauth_credentials_path)?;

    println!(
        "Loaded Google OAuth configuration for project: {}",
        credentials.installed.project_id
    );

    let (server, address) = callback::start_server()?;
    println!("Started local server at {}", address);

    let socket_addr = address
        .to_ip()
        .ok_or_else(|| anyhow::anyhow!("Invalid server address"))?;
    let redirect_uri = format!("http://localhost:{}/", socket_addr.port());
    println!("Using redirect URI: {}", redirect_uri);

    let google_client = GoogleCalendarClient::new(&credentials.installed)?;
    let flow = google_client.create_auth_flow(&redirect_uri)?;

    println!("Ouvre cette URL dans ton navigateur :");
    println!("{}", flow.auth_url());

    let (code, state) = callback::wait_for_callback(&server)?;
    println!("Received authorization code");

    flow.validate_csrf(&state)?;
    println!("CSRF token validated successfully.");

    let tokens = google_client.exchange_code_for_token(flow, &code).await?;
    let refresh_token = tokens
        .refresh_token()
        .ok_or_else(|| anyhow::anyhow!("Google did not return a refresh token"))?;

    google_calendar::token::save_refresh_token(
        refresh_token.secret(),
        &config.google_calendar.refresh_token_path,
    )?;
    println!("Refresh token saved successfully.");

    Ok(())
}

pub async fn run() -> anyhow::Result<()> {
    let config = AppConfig::load(APP_CONFIG_PATH)?;
    if let Some(weather_config) = &config.weather {
        let localization =
            crate::localization::WeatherLocalization::load(&weather_config.language)?;
        println!(
            "{} {} :",
            localization.forecast_title, weather_config.location_name
        );
        let forecast = crate::services::weather::fetch_forecast(
            weather_config.latitude,
            weather_config.longitude,
            weather_config.forecast_days,
        )
        .await?;
        for day in 0..forecast.daily.time.len() {
            println!(
                "{} — {}, {:.0} {} {:.0} °C, {} {} %",
                forecast.daily.time[day],
                localization.condition(forecast.daily.weather_code[day]),
                forecast.daily.temperature_2m_min[day],
                localization.temperature_range_separator,
                forecast.daily.temperature_2m_max[day],
                localization.rain_probability,
                forecast.daily.precipitation_probability_max[day],
            );
        }
    }
    let credentials = google_calendar::load_config(&config.google_calendar.oauth_credentials_path)?;
    let refresh_token =
        google_calendar::token::load_refresh_token(&config.google_calendar.refresh_token_path)?;
    let google_client = GoogleCalendarClient::new(&credentials.installed)?;
    let access_token = google_client.refresh_access_token(&refresh_token).await?;

    let calendar = google_client
        .get_calendar_by_name(&access_token, &config.google_calendar.calendar_name)
        .await?
        .ok_or_else(|| anyhow::anyhow!("No matching calendar found"))?;

    let response = google_client
        .fetch_events(&access_token, &calendar.id)
        .await?;
    let calendar = google_calendar::mapper::map_calendar(
        config.google_calendar.calendar_name,
        response.items,
    )?;

    Ok(())
}
