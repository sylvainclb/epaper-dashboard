use std::path::PathBuf;

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub google_calendar: GoogleCalendarConfig,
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
