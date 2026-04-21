use axum::{
    Router, routing::get, Json, extract::State,
};
use serde::Serialize;
use chrono::{Utc, Datelike};
use sqlx::Row;
use crate::{AppState, AppError, AppResult, jwt::JwtClaims};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/users", get(list_users))
        .route("/settings", get(get_settings).post(update_settings))
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub user_id: String,
    pub username: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct UserListResp {
    pub users: Vec<UserInfo>,
}

#[derive(Debug, Serialize)]
pub struct SettingsResp {
    pub goal_ml: i32,
    pub reminder_start_hour: i32,
    pub reminder_end_hour: i32,
    pub reminder_lunch_start: i32,
    pub reminder_lunch_end: i32,
}

#[derive(Debug, serde::Deserialize)]
pub struct UpdateSettingsReq {
    pub goal_ml: Option<i32>,
    pub reminder_start_hour: Option<i32>,
    pub reminder_end_hour: Option<i32>,
    pub reminder_lunch_start: Option<i32>,
    pub reminder_lunch_end: Option<i32>,
}

async fn list_users(
    State(state): State<AppState>,
    claims: JwtClaims,
) -> AppResult<Json<UserListResp>> {
    if claims.role != "admin" {
        return Err(AppError::Forbidden);
    }

    let rows = sqlx::query("SELECT id, username, role, created_at FROM users ORDER BY created_at DESC")
        .fetch_all(&state.db)
        .await?;

    let users: Vec<UserInfo> = rows.iter().map(|r| {
        let created: chrono::DateTime<Utc> = r.get("created_at");
        UserInfo {
            user_id: r.get("id"),
            username: r.get("username"),
            role: r.get("role"),
            created_at: created.to_string(),
        }
    }).collect();

    Ok(Json(UserListResp { users }))
}

async fn get_settings(
    State(state): State<AppState>,
    claims: JwtClaims,
) -> AppResult<Json<SettingsResp>> {
    let row = sqlx::query(
        "SELECT goal_ml, reminder_start_hour, reminder_end_hour, COALESCE(reminder_lunch_start, 12) as reminder_lunch_start, COALESCE(reminder_lunch_end, 13) as reminder_lunch_end FROM water_settings WHERE user_id = $1"
    )
    .bind(&claims.sub)
    .fetch_optional(&state.db)
    .await?;

    match row {
        Some(r) => Ok(Json(SettingsResp {
            goal_ml: r.get("goal_ml"),
            reminder_start_hour: r.get("reminder_start_hour"),
            reminder_end_hour: r.get("reminder_end_hour"),
            reminder_lunch_start: r.get("reminder_lunch_start"),
            reminder_lunch_end: r.get("reminder_lunch_end"),
        })),
        None => Ok(Json(SettingsResp {
            goal_ml: 2000,
            reminder_start_hour: 8,
            reminder_end_hour: 20,
            reminder_lunch_start: 12,
            reminder_lunch_end: 13,
        })),
    }
}

async fn update_settings(
    State(state): State<AppState>,
    claims: JwtClaims,
    Json(payload): Json<UpdateSettingsReq>,
) -> AppResult<Json<serde_json::Value>> {
    let goal = payload.goal_ml.unwrap_or(2000);
    let start = payload.reminder_start_hour.unwrap_or(8);
    let end = payload.reminder_end_hour.unwrap_or(20);
    let lunch_start = payload.reminder_lunch_start.unwrap_or(12);
    let lunch_end = payload.reminder_lunch_end.unwrap_or(13);

    sqlx::query(
        r#"
        INSERT INTO water_settings (user_id, goal_ml, reminder_start_hour, reminder_end_hour, reminder_lunch_start, reminder_lunch_end, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, NOW())
        ON CONFLICT (user_id) DO UPDATE SET goal_ml = EXCLUDED.goal_ml, reminder_start_hour = EXCLUDED.reminder_start_hour, reminder_end_hour = EXCLUDED.reminder_end_hour, reminder_lunch_start = EXCLUDED.reminder_lunch_start, reminder_lunch_end = EXCLUDED.reminder_lunch_end, updated_at = EXCLUDED.updated_at
        "#
    )
    .bind(&claims.sub)
    .bind(goal)
    .bind(start)
    .bind(end)
    .bind(lunch_start)
    .bind(lunch_end)
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({ "success": true })))
}
