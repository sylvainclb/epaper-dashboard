mod services;

use services::google_calendar::auth::GoogleAuth;
use services::google_calendar::callback;

use oauth2::TokenResponse;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load the Google OAuth configuration from the JSON file.
    let credentials = services::google_calendar::load_config(
        "secrets/google-oauth.json"
    )?;

    println!("Loaded Google OAuth configuration for project: {}", credentials.installed.project_id);

    // Start the local server to listen for the OAuth callback.
    let (server, address) = callback::start_server()?;

    println!("Started local server at {}", address);

    // Get the socket address and construct the redirect URI.
    let socket_addr = address
    .to_ip()
    .ok_or_else(|| anyhow::anyhow!("Invalid server address"))?;

    let redirect_uri = format!("http://localhost:{}/", socket_addr.port()); 

    println!("Using redirect URI: {}", redirect_uri);

    let mut google_auth = GoogleAuth::new(&credentials.installed, &redirect_uri)?;

    // open navigator with the authorization URL
    println!("Ouvre cette URL dans ton navigateur :");
    println!("{}", google_auth.auth_url());

    let (code, state) = callback::wait_for_callback(&server)?;

    println!("Received authorization code: {}", code);


    google_auth.validate_csrf(&state)?;

    println!("CSRF token validated successfully.");

    let tokens = google_auth.exchange_code_for_token(&code).await?;
   
   let refresh_token = tokens
    .refresh_token()
    .ok_or_else(|| anyhow::anyhow!("Google did not return a refresh token"))?;

    services::google_calendar::token::save_refresh_token(refresh_token.secret(), "secrets/refresh_token.txt")?;

    Ok(())
}