use super::GoogleOAuthConfig;
use oauth2::basic::BasicClient;
use oauth2::{
    AuthorizationCode, CsrfToken, EndpointNotSet, EndpointSet, PkceCodeChallenge, PkceCodeVerifier,
    Scope, TokenResponse,
};

pub struct GoogleAuth {
    client: BasicClient<EndpointSet, EndpointNotSet, EndpointNotSet, EndpointNotSet, EndpointSet>,
    pub http_client: oauth2::reqwest::Client,
}
pub struct GoogleOAuthFlow {
    pkce_verifier: PkceCodeVerifier,
    csrf_token: CsrfToken,
    auth_url: oauth2::url::Url,
    redirect_uri: oauth2::RedirectUrl,
}

impl GoogleAuth {
    pub fn new(config: &GoogleOAuthConfig) -> anyhow::Result<Self> {
        let client = BasicClient::new(oauth2::ClientId::new(config.client_id.clone()))
            .set_client_secret(oauth2::ClientSecret::new(config.client_secret.clone()))
            .set_auth_uri(oauth2::AuthUrl::new(config.auth_uri.clone())?)
            .set_token_uri(oauth2::TokenUrl::new(config.token_uri.clone())?);

        let http_client = oauth2::reqwest::ClientBuilder::new()
            .redirect(oauth2::reqwest::redirect::Policy::none())
            .build()?;

        Ok(Self {
            client,
            http_client,
        })
    }

    pub async fn refresh_access_token(&self, refresh_token: &str) -> anyhow::Result<String> {
        let new_token = self
            .client
            .exchange_refresh_token(&oauth2::RefreshToken::new(refresh_token.to_string()))
            .request_async(&self.http_client)
            .await?;
        Ok(new_token.access_token().secret().to_string())
    }

    pub fn create_auth_flow(&self, redirect_uri: &str) -> anyhow::Result<GoogleOAuthFlow> {
        let redirect_uri = oauth2::RedirectUrl::new(redirect_uri.to_string())?;
        let client = self.client.clone().set_redirect_uri(redirect_uri.clone());
        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        let (auth_url, csrf_token) = client
            .authorize_url(CsrfToken::new_random)
            .add_scope(Scope::new(
                "https://www.googleapis.com/auth/calendar.readonly".to_string(),
            ))
            .add_extra_param("access_type", "offline")
            .add_extra_param("prompt", "consent")
            .set_pkce_challenge(pkce_challenge)
            .url();

        Ok(GoogleOAuthFlow {
            pkce_verifier,
            csrf_token,
            auth_url,
            redirect_uri,
        })
    }
}

impl GoogleOAuthFlow {
    pub fn auth_url(&self) -> &oauth2::url::Url {
        &self.auth_url
    }

    pub fn validate_csrf(&self, received_state: &str) -> anyhow::Result<()> {
        if self.csrf_token.secret() != received_state {
            anyhow::bail!("Invalid OAuth state: possible CSRF attack");
        }

        Ok(())
    }

    pub async fn exchange_code_for_token(
        self,
        google_auth: &GoogleAuth,
        code: &str,
    ) -> anyhow::Result<
        oauth2::StandardTokenResponse<oauth2::EmptyExtraTokenFields, oauth2::basic::BasicTokenType>,
    > {
        let token_result = google_auth
            .client
            .exchange_code(AuthorizationCode::new(code.to_string()))
            .set_redirect_uri(std::borrow::Cow::Borrowed(&self.redirect_uri))
            .set_pkce_verifier(self.pkce_verifier)
            .request_async(&google_auth.http_client)
            .await?;

        Ok(token_result)
    }
}
