//Autor: Divjot
use axum::{routing::get, Router};
use sqlx::PgPool;

use crate::query_handler;

pub fn create_routes(pool: PgPool) -> Router {
    Router::new()
        .route("/api/habits", get(query_handler::get_habits))
        .route("/api/events", get(query_handler::get_events))
        .with_state(pool)
}