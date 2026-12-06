use axum::{
    extract::{FromRef, FromRequestParts},
    http::{
        StatusCode,
        header::{AUTHORIZATION, WWW_AUTHENTICATE},
    },
    response::{IntoResponse, Response},
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Debug, Serialize)]
pub struct Claims {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    #[serde(default)]
    pub roles: Vec<String>,
}

#[derive(Clone)]
pub struct JwtConfig {
    pub decoding_key: DecodingKey,
    pub validation: Validation,
}

impl JwtConfig {
    pub fn from_env() -> Result<Self, String> {
        let jwt_public_key_path = JwtConfig::required_env("JWT_PUBLIC_KEY_PATH")?;
        let jwt_issuer = JwtConfig::required_env("JWT_ISSUER")?;
        let jwt_audience = JwtConfig::required_env("JWT_AUDIENCE")?;

        let jwt_public_key = std::fs::read(&jwt_public_key_path)
            .map_err(|_| format!("cannot read public key at {jwt_public_key_path}"))?;

        JwtConfig::new(&jwt_public_key, &jwt_issuer, &jwt_audience)
    }

    fn required_env(name: &str) -> Result<String, String> {
        std::env::var(name).map_err(|_| format!("{name} is missing"))
    }

    fn verify(&self, token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let token_data =
            jsonwebtoken::decode::<Claims>(token, &self.decoding_key, &self.validation)?;
        Ok(token_data.claims)
    }

    fn new(public_key_pem: &[u8], issuer: &str, audience: &str) -> Result<Self, String> {
        let decoding_key = DecodingKey::from_rsa_pem(public_key_pem)
            .map_err(|_| "Couldn't decode the key.".to_string())?;

        let mut validation = Validation::new(Algorithm::RS256);

        validation.set_issuer(&[issuer]);
        validation.set_audience(&[audience]);
        validation.set_required_spec_claims(&["exp", "iss", "aud", "sub"]);
        validation.leeway = 10;
        Ok(JwtConfig {
            decoding_key,
            validation,
        })
    }
}

pub struct CurrentUser {
    pub sub: String,
    pub roles: Vec<String>,
}

impl CurrentUser {
    pub fn is_admin(&self) -> bool {
        self.roles.iter().any(|r| r == "admin")
    }
}

// We create an extractor
impl<S> FromRequestParts<S> for CurrentUser
where
    S: Send + Sync,
    JwtConfig: FromRef<S>,
{
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let header = parts.headers.get(AUTHORIZATION).ok_or(AuthError)?;
        let header_str = header.to_str().map_err(|_| AuthError)?;
        let token = header_str.strip_prefix("Bearer ").ok_or(AuthError)?;
        let config = JwtConfig::from_ref(state);
        let claims = config.verify(token).map_err(|_| AuthError {})?;
        Ok(CurrentUser {
            sub: claims.sub,
            roles: claims.roles,
        })
    }
}

pub struct AuthError;

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        (
            StatusCode::UNAUTHORIZED,
            [(WWW_AUTHENTICATE, "Bearer")],
            "Unauthorized access",
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{EncodingKey, Header, encode};

    const PRIVATE_KEY: &[u8] = include_bytes!("../../auth-service/keys/private.pem");
    const PUBLIC_KEY: &[u8] = include_bytes!("../keys/public.pem");
    const TEST_ISSUER: &str = "http://localhost:4000";
    const TEST_AUDIENCE: &str = "tasks-api";

    fn valid_claims() -> Claims {
        let now = chrono::Utc::now().timestamp();

        Claims {
            iss: TEST_ISSUER.to_string(),
            aud: TEST_AUDIENCE.to_string(),
            sub: "u_test".to_string(),
            exp: now + 900,
            iat: now,
            roles: vec!["user".to_string()],
        }
    }

    fn config() -> JwtConfig {
        JwtConfig::new(PUBLIC_KEY, TEST_ISSUER, TEST_AUDIENCE).expect("JwtConfig config issue")
    }

    fn sign(claims: &Claims) -> String {
        let header = Header::new(Algorithm::RS256);
        let encoding_key = EncodingKey::from_rsa_pem(PRIVATE_KEY).expect("Invalid encoding key");
        encode(&header, claims, &encoding_key).expect("Encoding issue")
    }

    #[test]
    fn check_sub() {
        let claims = valid_claims();
        let token = sign(&claims);
        let new_claims = config()
            .verify(&token)
            .expect("The valid token should pass");
        assert_eq!(new_claims.sub, claims.sub);
    }

    #[test]
    fn rejects_wrong_audience() {
        let mut claims = valid_claims();
        claims.aud = "billing-api".to_string();
        let token = sign(&claims);
        let res = config().verify(&token);
        assert!(res.is_err());
    }

    #[test]
    fn rejects_wrong_issuer() {
        let mut claims = valid_claims();
        claims.iss = "http://evil.example".to_string();
        let token = sign(&claims);
        let res = config().verify(&token);
        assert!(res.is_err());
    }

    #[test]
    fn rejects_expired_token() {
        let mut claims = valid_claims();
        claims.exp = chrono::Utc::now().timestamp() - 60;
        let token = sign(&claims);
        let res = config().verify(&token);
        assert!(res.is_err());
    }
}
