use axum::{
    Router, routing::{post, get},
    Json, extract::State,
};
use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration, NaiveDate, Datelike, TimeZone};
use chrono_tz::Asia::Shanghai;
use sqlx::Row;
use crate::{AppState, AppResult, jwt::JwtClaims};

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/add", post(add_water))
        .route("/status", get(get_status))
        .route("/report", get(get_report))
        .route("/weekly", get(get_weekly_report))
}

#[derive(Debug, Deserialize)]
pub struct AddWaterReq {
    pub amount_ml: i32,
}

#[derive(Debug, Serialize)]
pub struct WaterStatusResp {
    pub total_ml: i32,
    pub goal_ml: i32,
    pub remaining: i32,
    pub date: String,
}

#[derive(Debug, Serialize)]
pub struct WaterReportResp {
    pub date: String,
    pub total_ml: i32,
    pub goal_ml: i32,
    pub pct: i32,
    pub bar: String,
    pub logs: Vec<WaterLogEntry>,
}

#[derive(Debug, Serialize)]
pub struct WaterLogEntry {
    pub time: String,
    pub amount_ml: i32,
}

#[derive(Debug, Serialize)]
pub struct WeeklyReportResp {
    pub start_date: String,
    pub end_date: String,
    pub days: Vec<DailyData>,
    pub total_ml: i32,
    pub daily_avg: i32,
    pub days_met: i32,
    pub overall_pct: i32,
}

#[derive(Debug, Serialize)]
pub struct DailyData {
    pub date: String,
    pub total_ml: i32,
    pub goal_ml: i32,
    pub pct: i32,
    pub bar: String,
    pub met: bool,
}

fn make_bar(pct: i32) -> String {
    let filled = (pct / 5) as usize;
    let empty = 20 - filled;
    format!("{}░{}", "█".repeat(filled), "░".repeat(empty))
}

async fn add_water(
    State(state): State<AppState>,
    claims: JwtClaims,
    Json(payload): Json<AddWaterReq>,
) -> AppResult<Json<serde_json::Value>> {
    let today = Utc::now().with_timezone(&Shanghai).date_naive();
    let now = Utc::now();

    // Insert log
    sqlx::query(
        "INSERT INTO water_log (user_id, drank_at, amount_ml) VALUES ($1, $2, $3)"
    )
    .bind(&claims.sub)
    .bind(now)
    .bind(payload.amount_ml)
    .execute(&state.db)
    .await?;

    // Upsert daily
    let row = sqlx::query(
        r#"
        INSERT INTO water_daily (user_id, log_date, total_ml, goal_ml, updated_at)
        VALUES ($1, $2, $3, 2000, $4)
        ON CONFLICT (user_id, log_date)
        DO UPDATE SET total_ml = water_daily.total_ml + EXCLUDED.total_ml, updated_at = EXCLUDED.updated_at
        RETURNING total_ml
        "#
    )
    .bind(&claims.sub)
    .bind(today)
    .bind(payload.amount_ml)
    .bind(now)
    .fetch_one(&state.db)
    .await?;

    let total: i32 = row.get("total_ml");

    Ok(Json(serde_json::json!({
        "success": true,
        "total_ml": total,
        "remaining": 2000 - total
    })))
}

async fn get_status(
    State(state): State<AppState>,
    claims: JwtClaims,
) -> AppResult<Json<WaterStatusResp>> {
    let today = Utc::now().with_timezone(&Shanghai).date_naive();

    let row = sqlx::query(
        "SELECT total_ml, goal_ml FROM water_daily WHERE user_id = $1 AND log_date = $2"
    )
    .bind(&claims.sub)
    .bind(today)
    .fetch_optional(&state.db)
    .await?;

    let (total_ml, goal_ml) = match row {
        Some(r) => (r.get::<i32, _>("total_ml"), r.get::<i32, _>("goal_ml")),
        None => (0, 2000),
    };

    Ok(Json(WaterStatusResp {
        total_ml,
        goal_ml,
        remaining: goal_ml - total_ml,
        date: today.to_string(),
    }))
}

async fn get_report(
    State(state): State<AppState>,
    claims: JwtClaims,
) -> AppResult<Json<WaterReportResp>> {
    let today = Utc::now().with_timezone(&Shanghai).date_naive();

    let row = sqlx::query(
        "SELECT total_ml, goal_ml FROM water_daily WHERE user_id = $1 AND log_date = $2"
    )
    .bind(&claims.sub)
    .bind(today)
    .fetch_optional(&state.db)
    .await?;

    let (total_ml, goal_ml) = match row {
        Some(r) => (r.get::<i32, _>("total_ml"), r.get::<i32, _>("goal_ml")),
        None => (0, 2000),
    };

    let pct = if goal_ml > 0 { (total_ml * 100 / goal_ml).min(100) } else { 0 };

    // Get logs
    let rows = sqlx::query(
        "SELECT drank_at, amount_ml FROM water_log WHERE user_id = $1 AND DATE(drank_at) = $2 ORDER BY drank_at"
    )
    .bind(&claims.sub)
    .bind(today)
    .fetch_all(&state.db)
    .await?;

    let logs: Vec<WaterLogEntry> = rows.iter().map(|r| {
        let dt: chrono::DateTime<Utc> = r.get("drank_at");
        let shanghai_dt = dt.with_timezone(&Shanghai);
        WaterLogEntry {
            time: shanghai_dt.format("%H:%M").to_string(),
            amount_ml: r.get("amount_ml"),
        }
    }).collect();

    Ok(Json(WaterReportResp {
        date: today.to_string(),
        total_ml,
        goal_ml,
        pct,
        bar: make_bar(pct),
        logs,
    }))
}

async fn get_weekly_report(
    State(state): State<AppState>,
    claims: JwtClaims,
) -> AppResult<Json<WeeklyReportResp>> {
    let today = Utc::now().with_timezone(&Shanghai).date_naive();
    let days_ago = today.weekday().num_days_from_monday() as i64;
    let week_start = today - Duration::days(days_ago + 6);
    let week_end = today;

    let rows = sqlx::query(
        "SELECT log_date, total_ml, goal_ml FROM water_daily WHERE user_id = $1 AND log_date >= $2 AND log_date <= $3"
    )
    .bind(&claims.sub)
    .bind(week_start)
    .bind(week_end)
    .fetch_all(&state.db)
    .await?;

    let mut day_map: std::collections::HashMap<NaiveDate, (i32, i32)> = std::collections::HashMap::new();
    for r in rows.iter() {
        let d: NaiveDate = r.get("log_date");
        let t: i32 = r.get("total_ml");
        let g: i32 = r.get("goal_ml");
        day_map.insert(d, (t, g));
    }

    let mut days = Vec::new();
    let mut total_ml = 0;
    let mut days_met = 0;
    let mut cur = week_start;

    while cur <= week_end {
        let (t, g) = day_map.get(&cur).copied().unwrap_or((0, 2000));
        let pct = if g > 0 { (t * 100 / g).min(100) } else { 0 };
        days.push(DailyData {
            date: cur.format("%m/%d %a").to_string(),
            total_ml: t,
            goal_ml: g,
            pct,
            bar: make_bar(pct),
            met: t >= g,
        });
        total_ml += t;
        if t >= g { days_met += 1; }
        cur += Duration::days(1);
    }

    let daily_avg = if !days.is_empty() { total_ml / days.len() as i32 } else { 0 };
    let overall_pct = if days.len() > 0 { (total_ml * 100 / (2000 * days.len() as i32)).min(100) } else { 0 };

    Ok(Json(WeeklyReportResp {
        start_date: week_start.to_string(),
        end_date: week_end.to_string(),
        days,
        total_ml,
        daily_avg,
        days_met,
        overall_pct,
    }))
}
