use std::path::PathBuf;

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub google_calendar: GoogleCalendarConfig,
    #[serde(default)]
    pub weather: Option<WeatherConfig>,
}

#[derive(Debug, Deserialize)]
pub struct WeatherConfig {
    pub latitude: f64,
    pub longitude: f64,
    pub location_name: String,
    #[serde(default = "default_forecast_days")]
    pub forecast_days: u8,
    #[serde(default = "default_weather_language")]
    pub language: String,
}

fn default_weather_language() -> String {
    "fr".to_owned()
}

fn default_forecast_days() -> u8 {
    5
}

#[derive(Debug, Deserialize)]
pub struct GoogleCalendarConfig {
    pub oauth_credentials_path: PathBuf,
    pub refresh_token_path: PathBuf,
    pub calendar_name: String,
}

impl AppConfig {
    pub fn load(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        let path = path.as_ref();
        let contents = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read application config at {}", path.display()))?;
        toml::from_str(&contents)
            .with_context(|| format!("Failed to parse application config at {}", path.display()))
    }
}
