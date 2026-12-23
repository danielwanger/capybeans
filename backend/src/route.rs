use crate::db::{calendar, habits, habits_entries, profiles};
use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use chrono::naive;
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Deserialize)]
struct UserQuery {
    user_id: Uuid,
}

//Deserialize von JSON zu Rustfelder
#[derive(Deserialize)]
struct RequestHabitEntry {
    user_id: Uuid,
    habit_id: i64,
    entry_date: naive::NaiveDate,
    completed: bool,
}

#[derive(Deserialize)]
struct RequestNewHabit {
    user_id: Uuid,
    name: String,
    description: Option<String>,
}

pub fn create_routes(pool: PgPool) -> Router {
    Router::new()
        .route("/api/habits", get(get_habits).post(new_habit))
        .route("/api/events", get(get_events))
        //.route("/api/habits_entries", get(get_habits_entries))
        .route(
            "/api/habits_entries",
            get(get_habits_entries).post(new_habit_entry),
        )
        .route("/api/profiles", get(get_profiles))
        .with_state(pool)
}

async fn get_habits(
    State(pool): State<PgPool>,
    Query(q): Query<UserQuery>,
) -> Result<Json<Vec<habits::Habit>>, StatusCode> {
    habits::list_habits(&pool, q.user_id)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("list_habits fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn new_habit(
    State(pool): State<PgPool>,
    Json(data): Json<RequestNewHabit>,
) -> Result<Json<habits::Habit>, StatusCode> {
    // Name vorher behandeln, Description ist ja optional
    let name = data.name.trim().to_string();
    if name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    habits::create_habit(&pool, data.user_id, name, data.description)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("create_habit fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn get_events(
    State(pool): State<PgPool>,
    Query(q): Query<UserQuery>,
) -> Result<Json<Vec<calendar::CalendarEvent>>, StatusCode> {
    calendar::list_events(&pool, q.user_id)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("list_events fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn get_habits_entries(
    State(pool): State<PgPool>,
    Query(q): Query<UserQuery>,
) -> Result<Json<Vec<habits_entries::HabitEntry>>, StatusCode> {
    habits_entries::list_habit_entries(&pool, q.user_id)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("list_habit_entries fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn new_habit_entry(
    State(pool): State<PgPool>,
    Json(data): Json<RequestHabitEntry>,
) -> Result<Json<habits_entries::HabitEntryResponse>, StatusCode> {
    habits_entries::save_habit_entry(
        &pool,
        data.user_id,
        data.habit_id,
        data.entry_date,
        data.completed,
    )
    .await
    .map(Json)
    .map_err(|e| {
        eprintln!("Capybara doesn't like the habit entry: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

async fn get_profiles(
    State(pool): State<PgPool>,
    Query(q): Query<UserQuery>,
) -> Result<Json<profiles::Profile>, StatusCode> {
    profiles::get_profile(&pool, q.user_id)
        .await
        .map_err(|e| {
            eprintln!("get_profile fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
