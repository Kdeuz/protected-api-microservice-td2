use chrono::Utc;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Claims {
    pub iss: String,
    pub aud: String,
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub roles: Vec<String>,
}

#[derive(Clone)]
pub struct JwtIssuer {
    pub encoding_key: EncodingKey,
    pub issuer: String,
    pub audience: String,
}

impl JwtIssuer {
    pub fn from_env() -> Result<Self, String> {
        let jwt_private_key_path = JwtIssuer::required_env("JWT_PRIVATE_KEY_PATH")?;
        let jwt_issuer = JwtIssuer::required_env("JWT_ISSUER")?;
        let jwt_audience = JwtIssuer::required_env("JWT_AUDIENCE")?;

        let jwt_private_key = std::fs::read(&jwt_private_key_path)
            .map_err(|_| format!("Cannot read private key at {jwt_private_key_path}"))?;
        let encoding_key = EncodingKey::from_rsa_pem(&jwt_private_key)
            .map_err(|_| "invalid private key".to_string())?;
        Ok(Self {
            encoding_key: encoding_key,
            issuer: jwt_issuer,
            audience: jwt_audience,
        })
    }

    fn required_env(name: &str) -> Result<String, String> {
        std::env::var(name).map_err(|_| format!("{name} is missing"))
    }

    pub fn issue(
        &self,
        sub: String,
        roles: Vec<String>,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let iat = Utc::now().timestamp();
        let exp = iat + 900;
        let claims = Claims {
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
            sub,
            roles,
            iat,
            exp,
        };

        jsonwebtoken::encode(&Header::new(Algorithm::RS256), &claims, &self.encoding_key)
    }
}
