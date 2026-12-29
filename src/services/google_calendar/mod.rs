use serde::Deserialize;

pub mod auth;
pub mod callback;
pub mod token;

#[derive(Debug, Deserialize)]
pub struct OAuthCredentials {
    pub installed: GoogleOAuthConfig,
}

#[derive(Debug, Deserialize)]
pub struct GoogleOAuthConfig {
    pub client_id: String,
    pub project_id: String,
    pub auth_uri: String,
    pub token_uri: String,
    pub auth_provider_x509_cert_url: String,
    pub client_secret: String,
    pub redirect_uris: Vec<String>,
}

pub fn load_config(
    path: impl AsRef<std::path::Path>,
) -> anyhow::Result<OAuthCredentials> {
    let config = std::fs::read_to_string(path)?;
    let credentials = serde_json::from_str(&config)?;
    Ok(credentials)
}