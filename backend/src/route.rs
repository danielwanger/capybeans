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
use crate::db::{calendar, habits};

#[derive(Deserialize)]
struct UserQuery{
    user_id: Uuid,
}

pub fn create_routes(pool: PgPool) -> Router {
    Router::new()
        .route("/api/habits", get(get_habits))
        .route("/api/events", get(get_events))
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