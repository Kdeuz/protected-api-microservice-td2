use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Redirect},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{AppState, google::AUTH_URL, users};

#[derive(Deserialize)]
pub struct CallbackParams {
    code: String,
    state: String,
}

#[derive(Serialize)]
pub struct TokenResponse {
    token: String,
}

/// Step 1: redirect the browser to Google (state + PKCE).
pub async fn login(State(app): State<AppState>) -> impl IntoResponse {
    let state = Uuid::new_v4().simple().to_string();
    let verifier = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));

    let url = reqwest::Url::parse_with_params(
        AUTH_URL,
        [
            ("response_type", "code"),
            ("client_id", app.google.client_id.as_str()),
            ("redirect_uri", app.google.redirect_uri.as_str()),
            ("scope", "openid email"),
            ("state", state.as_str()),
            ("code_challenge", challenge.as_str()),
            ("code_challenge_method", "S256"),
        ],
    )
    .expect("AUTH_URL is a valid URL");

    let cookie = format!("oauth={state}.{verifier}; HttpOnly; SameSite=Lax; Path=/; Max-Age=600");
    ([(header::SET_COOKIE, cookie)], Redirect::to(url.as_str()))
}

/// Step 2: Google sends the browser back with a code.
pub async fn callback(
    State(app): State<AppState>,
    headers: HeaderMap,
    Query(params): Query<CallbackParams>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let (state, verifier) = read_oauth_cookie(&headers).ok_or(StatusCode::BAD_REQUEST)?;
    if state != params.state {
        return Err(StatusCode::BAD_REQUEST);
    }

    let google_user = app
        .google
        .fetch_user(&app.http, &params.code, verifier)
        .await
        .map_err(|e| {
            eprintln!("google error: {e}");
            StatusCode::BAD_GATEWAY
        })?;

    let (id, role) = users::upsert(&app.db, &google_user.sub, &google_user.email)
        .await
        .map_err(internal)?;
    let token = app.issuer.issue(id, vec![role]).map_err(internal)?;

    Ok(Json(TokenResponse { token }))
}

fn read_oauth_cookie(headers: &HeaderMap) -> Option<(&str, &str)> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|c| c.trim().strip_prefix("oauth="))?
        .split_once('.')
}

fn internal(e: impl std::fmt::Display) -> StatusCode {
    eprintln!("internal error: {e}");
    StatusCode::INTERNAL_SERVER_ERROR
}
