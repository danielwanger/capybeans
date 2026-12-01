use axum::{routing::get, Router};
use sqlx::PgPool;

use crate::db::{habits::list_habits};

pub fn create_routes(pool: PgPool) -> Router {
    Router::new()
        .route("/api/habits", get(list_habits))
        .with_state(pool)
}