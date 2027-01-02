mod common;

use epaper_dashboard::config::AppConfig;
use std::fs;

const BASE: &str = "[google_calendar]\noauth_credentials_path = 'oauth.json'\nrefresh_token_path = 'token'\ncalendar_name = 'Work'\n";

#[test]
fn loads_weather_config_defaults_and_optional_section() {
    let dir = common::TempDir::new("config");
    let with_weather = dir.path().join("with-weather.toml");
    fs::write(
        &with_weather,
        format!("{BASE}\n[weather]\nlatitude = 48.8\nlongitude = 2.3\nlocation_name = 'Paris'\n"),
    )
    .unwrap();
    let weather = AppConfig::load(&with_weather).unwrap().weather.unwrap();
    assert_eq!(weather.forecast_days, 5);
    assert_eq!(weather.language, "fr");
    assert_eq!(weather.location_name, "Paris");

    let without_weather = dir.path().join("without-weather.toml");
    fs::write(&without_weather, BASE).unwrap();
    assert!(AppConfig::load(without_weather).unwrap().weather.is_none());
}

#[test]
fn reports_missing_file_and_invalid_toml() {
    let dir = common::TempDir::new("invalid-config");
    assert!(AppConfig::load(dir.path().join("missing.toml")).is_err());
    let invalid = dir.path().join("invalid.toml");
    fs::write(&invalid, "[google_calendar\n").unwrap();
    assert!(AppConfig::load(invalid).is_err());
}
