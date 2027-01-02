use std::collections::HashMap;

use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct WeatherLocalization {
    pub forecast_title: String,
    pub temperature_range_separator: String,
    pub rain_probability: String,
    conditions: HashMap<String, String>,
}

impl WeatherLocalization {
    pub fn load(language: &str) -> anyhow::Result<Self> {
        let contents = match language {
            "fr" => include_str!("../locales/fr.toml"),
            "en" => include_str!("../locales/en.toml"),
            other => anyhow::bail!("Unsupported weather language: {other}. Use 'fr' or 'en'."),
        };

        toml::from_str(contents).context("Failed to parse weather localization file")
    }

    pub fn condition(&self, weather_code: u8) -> &str {
        self.conditions
            .get(&weather_code.to_string())
            .map(String::as_str)
            .or_else(|| self.conditions.get("default").map(String::as_str))
            .unwrap_or("Unknown conditions")
    }
}
