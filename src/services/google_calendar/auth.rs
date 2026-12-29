use oauth2::{
    CsrfToken, 
    Scope,
    AuthorizationCode,
    PkceCodeChallenge,
    PkceCodeVerifier,
    EndpointSet, 
    EndpointNotSet,
};
use oauth2::basic::BasicClient;
use super::GoogleOAuthConfig;

pub struct GoogleAuth {
    client: BasicClient<
        EndpointSet,
        EndpointNotSet,
        EndpointNotSet,
        EndpointNotSet,
        EndpointSet,
    >,
    pkce_verifier: Option<PkceCodeVerifier>,
    csrf_token: CsrfToken,
    auth_url: oauth2::url::Url,
}

impl GoogleAuth {
    pub fn new(config: &GoogleOAuthConfig, redirect_uri: &str) -> anyhow::Result<Self> {
        let client = BasicClient::new(oauth2::ClientId::new(config.client_id.clone()))
        .set_client_secret(oauth2::ClientSecret::new(config.client_secret.clone()))
        .set_auth_uri(oauth2::AuthUrl::new(config.auth_uri.clone())?)
        .set_token_uri(oauth2::TokenUrl::new(config.token_uri.clone())?)
        .set_redirect_uri(
            oauth2::RedirectUrl::new(redirect_uri.to_string())?,
        );

        // Generate a PKCE challenge.
        let (pkce_challenge, pkce_verifier) = PkceCodeChallenge::new_random_sha256();

        // Generate the full authorization URL.
        let (auth_url, csrf_token) = client
            .authorize_url(CsrfToken::new_random)
            // Set the desired scopes.
            .add_scope(Scope::new("https://www.googleapis.com/auth/calendar.readonly".to_string()))
            .add_extra_param("access_type", "offline")
            .add_extra_param("prompt", "consent")
            // Set the PKCE code challenge.
            .set_pkce_challenge(pkce_challenge)
            .url();

            Ok(GoogleAuth {
                client,
                pkce_verifier: Some(pkce_verifier),
                csrf_token,
                auth_url,
            })
    }

    pub fn auth_url(&self) -> &oauth2::url::Url {
        &self.auth_url
    }

    pub fn csrf_token(&self) -> &CsrfToken {
        &self.csrf_token
    }

    pub fn validate_csrf(&self, received_state: &str) -> anyhow::Result<()> {
        if self.csrf_token.secret() != received_state {
            anyhow::bail!("Invalid OAuth state: possible CSRF attack");
        }

        Ok(())
    }

    pub async fn exchange_code_for_token(
        &mut self,
        code: &str,
    ) -> anyhow::Result<
        oauth2::StandardTokenResponse<
            oauth2::EmptyExtraTokenFields,
            oauth2::basic::BasicTokenType,
        >
    > {
        let http_client = oauth2::reqwest::ClientBuilder::new()
            .redirect(oauth2::reqwest::redirect::Policy::none())
            .build()?;

        let verifier = self.pkce_verifier
            .take()
            .ok_or_else(|| anyhow::anyhow!("PKCE verifier already used"))?;

        let token_result = self.client
            .exchange_code(AuthorizationCode::new(code.to_string()))
            .set_pkce_verifier(verifier)
            .request_async(&http_client)
            .await?;

        Ok(token_result)
    }
}

