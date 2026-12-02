use axum::{
    routing::get, 
    Router,
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use sqlx::PgPool;
use serde::Deserialize;
use uuid::Uuid;
use crate::db::{calendar, habits, habits_entries, profiles};

#[derive(Deserialize)]
struct UserQuery{
    user_id: Uuid,
}

pub fn create_routes(pool: PgPool) -> Router {
    Router::new()
        .route("/api/habits", get(get_habits))
        .route("/api/events", get(get_events))
        .route("/api/habits_entries", get(get_habits_entries))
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