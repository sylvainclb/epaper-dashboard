mod common;

use epaper_dashboard::services::google_calendar::token::{load_refresh_token, save_refresh_token};
use std::fs;

#[test]
fn saves_and_loads_trimmed_token_creating_parent_dirs() {
    let dir = common::TempDir::new("token");
    let path = dir.path().join("nested/token.sec");
    save_refresh_token("  secret-token\n", &path).unwrap();
    assert_eq!(load_refresh_token(&path).unwrap(), "secret-token");
    assert_eq!(fs::read_to_string(path).unwrap(), "secret-token");
}

#[test]
fn rejects_empty_token() {
    let dir = common::TempDir::new("empty-token");
    assert!(save_refresh_token(" \n ", dir.path().join("token")).is_err());
}
