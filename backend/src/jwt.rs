use serde::{Deserialize, Serialize};
use jsonwebtoken::{encode, decode, EncodingKey, DecodingKey, Header, Validation};
use chrono::{Utc, Duration};
use axum::{
    extract::{Request, FromRequestParts, State},
    http::request::Parts,
    middleware::Next,
    response::Response,
    Json,
};
use super::{AppState, AppError, AppResult};

const JWT_SECRET: &[u8] = b"water_service_super_secret_key_2024";

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct JwtClaims {
    pub sub: String,
    pub username: String,
    pub role: String,
    pub exp: usize,
    pub iat: usize,
}

impl JwtClaims {
    pub fn new(user_id: &str, username: &str, role: &str) -> Self {
        let now = Utc::now();
        let exp = (now + Duration::days(7)).timestamp() as usize;
        let iat = now.timestamp() as usize;
        Self {
            sub: user_id.to_string(),
            username: username.to_string(),
            role: role.to_string(),
            exp,
            iat,
        }
    }

    pub fn encode(&self) -> AppResult<String> {
        let token = encode(&Header::default(), self, &EncodingKey::from_secret(JWT_SECRET))?;
        Ok(token)
    }

    pub fn decode(token: &str) -> AppResult<Self> {
        let token_data = decode::<JwtClaims>(
            token,
            &DecodingKey::from_secret(JWT_SECRET),
            &Validation::default(),
        )?;
        Ok(token_data.claims)
    }
}

#[async_trait::async_trait]
impl<S: Send + Sync> FromRequestParts<S> for JwtClaims {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        Self::decode(auth_header)
    }
}

pub async fn auth_middleware(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = request
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(AppError::Unauthorized)?;

    let claims = JwtClaims::decode(auth_header)?;

    request.extensions_mut().insert(claims);
    Ok(next.run(request).await)
}
