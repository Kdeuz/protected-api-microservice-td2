use serde::Deserialize;

pub const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";

#[derive(Clone)]
pub struct GoogleConfig {
    pub client_id: String,
    client_secret: String,
    pub redirect_uri: String,
}

#[derive(Deserialize)]
struct TokenReply {
    access_token: String,
}

#[derive(Deserialize)]
pub struct GoogleUser {
    pub sub: String,
    pub email: String,
}

impl GoogleConfig {
    pub fn from_env() -> Result<Self, String> {
        let var = |name: &str| std::env::var(name).map_err(|_| format!("{name} is missing"));
        Ok(Self {
            client_id: var("GOOGLE_CLIENT_ID")?,
            client_secret: var("GOOGLE_CLIENT_SECRET")?,
            redirect_uri: var("GOOGLE_REDIRECT_URI")?,
        })
    }

    /// Exchanges the authorization code, then asks Google who the user is.
    pub async fn fetch_user(
        &self,
        http: &reqwest::Client,
        code: &str,
        verifier: &str,
    ) -> Result<GoogleUser, reqwest::Error> {
        let tokens: TokenReply = http
            .post(TOKEN_URL)
            .form(&[
                ("grant_type", "authorization_code"),
                ("code", code),
                ("client_id", self.client_id.as_str()),
                ("client_secret", self.client_secret.as_str()),
                ("redirect_uri", self.redirect_uri.as_str()),
                ("code_verifier", verifier),
            ])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        http.get(USERINFO_URL)
            .bearer_auth(tokens.access_token)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}
