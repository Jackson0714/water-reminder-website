use axum::{
    Router, routing::post,
    Json, extract::State,
};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use crate::{AppState, AppError, AppResult, jwt::JwtClaims};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(login))
        .route("/register", post(register))
}

#[derive(Debug, Deserialize)]
pub struct LoginReq {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterReq {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResp {
    pub token: String,
    pub user_id: String,
    pub username: String,
    pub role: String,
}

async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginReq>,
) -> AppResult<Json<AuthResp>> {
    let row = sqlx::query(
        "SELECT id, username, password_hash, role FROM users WHERE username = $1"
    )
    .bind(&payload.username)
    .fetch_optional(&state.db)
    .await?;

    let row = row.ok_or_else(|| AppError::Unauthorized)?;

    let stored_hash: String = row.get("password_hash");
    bcrypt::verify(&payload.password, &stored_hash)
        .map_err(|_| AppError::Unauthorized)?;

    let user_id: String = row.get("id");
    let username: String = row.get("username");
    let role: String = row.get("role");

    let claims = JwtClaims::new(&user_id, &username, &role);
    let token = claims.encode()?;

    Ok(Json(AuthResp { token, user_id, username, role }))
}

async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterReq>,
) -> AppResult<Json<AuthResp>> {
    if payload.username.len() < 3 || payload.password.len() < 6 {
        return Err(AppError::BadRequest("Username must be 3+ chars, password 6+ chars".into()));
    }

    let hashed = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)?;
    let user_id = uuid::Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO users (id, username, password_hash, role) VALUES ($1, $2, $3, $4)"
    )
    .bind(&user_id)
    .bind(&payload.username)
    .bind(&hashed)
    .bind("user")
    .execute(&state.db)
    .await
    .map_err(|e| {
        if e.to_string().contains("duplicate key") {
            AppError::BadRequest("Username already exists".into())
        } else {
            AppError::Db(e)
        }
    })?;

    let claims = JwtClaims::new(&user_id, &payload.username, "user");
    let token = claims.encode()?;

    Ok(Json(AuthResp {
        token,
        user_id,
        username: payload.username,
        role: "user".to_string(),
    }))
}
