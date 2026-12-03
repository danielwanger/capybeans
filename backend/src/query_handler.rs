/*
Der folgende Code ist veraltet:

use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{Habit,CalendarEvent};

#[derive(Debug, Deserialize)]
pub struct UserQuery {
    pub user_id: Uuid,
}

pub async fn get_habits(
    State(pool): State<PgPool>,
    Query(query): Query<UserQuery>,
) -> Result<Json<Vec<Habit>>, (StatusCode, String)> {
    let habits = sqlx::query_as::<_, Habit>(
        r#"
        SELECT id, user_id, name, description
        FROM public.habits
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#
    )
    .bind(query.user_id)
    .fetch_all(&pool)
    .await
    .map_err(|error| {
        eprintln!("Database query failed: {error}");
        (StatusCode::INTERNAL_SERVER_ERROR, "Could not load habits".to_string())
    })?;

    Ok(Json(habits))
}



pub async fn get_events(
    State(pool): State<PgPool>,
    Query(query): Query<UserQuery>,
) -> Result<Json<Vec<CalendarEvent>>, (StatusCode, String)> {
    let events = sqlx::query_as::<_, CalendarEvent>(
        r#"
        SELECT id, user_id, title, description
        FROM public.calendar_events
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#
    )
    .bind(query.user_id)
    .fetch_all(&pool)
    .await
    .map_err(|error| {
        eprintln!("Database query failed: {error}");
        (StatusCode::INTERNAL_SERVER_ERROR, "Could not load events".to_string())
    })?;

    Ok(Json(events))
}

*/