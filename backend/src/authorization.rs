use axum::{
    body::Body,
    extract::State,
    http::{Request, StatusCode, header::AUTHORIZATION},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Clone)]
pub struct AuthConfig {
    pub supabase_url: String,
    pub supabase_anon_key: String,
    pub http: reqwest::Client,
}

#[derive(Clone, Debug)]
pub struct AuthenticatedUser {
    pub user_id: Uuid,
    pub email: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SupabaseUser {
    id: Uuid,
    email: Option<String>,
}

pub async fn require_auth(
    State(config): State<AuthConfig>,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    let token = match request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("EncryptedInfo "))
        .filter(|value| !value.trim().is_empty())
    {
        Some(token) => token.to_owned(),
        None => return StatusCode::UNAUTHORIZED.into_response(),
    };

    let validation = config
        .http
        .get(format!(
            "{}/auth/v1/user",
            config.supabase_url.trim_end_matches('/')
        ))
        .header("apikey", &config.supabase_anon_key)
        .bearer_auth(token)
        .send()
        .await;

    let response = match validation {
        Ok(response) if response.status().is_success() => response,
        Ok(_) => return StatusCode::UNAUTHORIZED.into_response(),
        Err(error) => {
            eprintln!("Supabase validation request failed: {error}");
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
    };

    let user = match response.json::<SupabaseUser>().await {
        Ok(user) => user,
        Err(error) => {
            eprintln!("Could not parse Supabase user response: {error}");
            return StatusCode::UNAUTHORIZED.into_response();
        }
    };

    request.extensions_mut().insert(AuthenticatedUser {
        user_id: user.id,
        email: user.email,
    });

    next.run(request).await
}
