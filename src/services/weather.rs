use anyhow::Context;
use chrono::NaiveDate;
use serde::Deserialize;

const FORECAST_URL: &str = "https://api.open-meteo.com/v1/forecast";

#[derive(Debug, Deserialize)]
pub struct Forecast {
    pub daily: DailyForecast,
}

#[derive(Debug, Deserialize)]
pub struct DailyForecast {
    pub time: Vec<NaiveDate>,
    pub weather_code: Vec<u8>,
    pub temperature_2m_max: Vec<f32>,
    pub temperature_2m_min: Vec<f32>,
    pub precipitation_probability_max: Vec<u8>,
}

pub async fn fetch_forecast(
    latitude: f64,
    longitude: f64,
    forecast_days: u8,
) -> anyhow::Result<Forecast> {
    anyhow::ensure!(
        (1..=16).contains(&forecast_days),
        "forecast_days must be between 1 and 16"
    );

    let response = reqwest::Client::new()
        .get(FORECAST_URL)
        .query(&[
            ("latitude", latitude.to_string()),
            ("longitude", longitude.to_string()),
            (
                "daily",
                "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max"
                    .to_owned(),
            ),
            ("forecast_days", forecast_days.to_string()),
            ("timezone", "auto".to_owned()),
        ])
        .send()
        .await
        .context("Failed to request Open-Meteo forecast")?
        .error_for_status()
        .context("Open-Meteo returned an error status")?
        .json::<Forecast>()
        .await
        .context("Failed to decode Open-Meteo forecast")?;

    Ok(response)
}
