use crate::{
    authorization::{AuthConfig, AuthenticatedUser, require_auth},
    db::{calendar, habits, habits_entries, profiles},
};
use axum::{
    Extension, Json, Router,
    extract::{Query, State},
    http::StatusCode,
    middleware,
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

#[derive(Debug, Deserialize)]
struct CreateHabitRequest {
    name: String,
    description: Option<String>,
}

//Deserialize von JSON zu Rustfelder
#[derive(Deserialize)]
struct RequestHabitEntry {
    // user_id: Uuid, //user_id not to be used, but only JWT
    habit_id: i64,
    entry_date: naive::NaiveDate,
    completed: bool,
}

pub fn create_routes(pool: PgPool, auth: AuthConfig) -> Router {
    Router::new()
        .route("/api/habits", get(get_habits).post(create_habit))
        .route("/api/events", get(get_events))
        //.route("/api/habits_entries", get(get_habits_entries))
        .route(
            "/api/habits_entries",
            get(get_habits_entries).post(new_habit_entry),
        )
        .route("/api/profiles", get(get_profiles))
        // All API routes above require a valid Supabase access token.
        .route_layer(middleware::from_fn_with_state(auth, require_auth))
        .with_state(pool)
}

async fn get_habits(
    State(pool): State<PgPool>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<habits::Habit>>, StatusCode> {
    habits::list_habits(&pool, user.user_id)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("list_habits fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn create_habit(
    State(pool): State<PgPool>,
    Extension(user): Extension<AuthenticatedUser>,
    Json(data): Json<CreateHabitRequest>,
) -> Result<(StatusCode, Json<habits::Habit>), StatusCode> {
    let name = data.name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(StatusCode::BAD_REQUEST);
    }
    if data.description.as_ref().is_some_and(|d| d.len() > 500) {
        return Err(StatusCode::BAD_REQUEST);
    }

    let habit = sqlx::query_as::<_, habits::Habit>(
        r#"INSERT INTO public.habits (user_id, name, description)
           VALUES ($1, $2, $3)
           RETURNING id, user_id, name, description, created_at"#,
    )
    .bind(user.user_id)
    .bind(name)
    .bind(data.description.unwrap_or_default())
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        eprintln!("create_habit failed: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    Ok((StatusCode::CREATED, Json(habit)))
}

async fn get_events(
    State(pool): State<PgPool>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<calendar::CalendarEvent>>, StatusCode> {
    calendar::list_events(&pool, user.user_id)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("list_events fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn get_habits_entries(
    State(pool): State<PgPool>,
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<Vec<habits_entries::HabitEntry>>, StatusCode> {
    habits_entries::list_habit_entries(&pool, user.user_id)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("list_habit_entries fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
}

async fn new_habit_entry(
    State(pool): State<PgPool>,
    Extension(user): Extension<AuthenticatedUser>,
    Json(data): Json<RequestHabitEntry>,
) -> Result<Json<habits_entries::HabitEntry>, StatusCode> {
    // only access your own habit
    let owns_habit = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM public.habits WHERE id = $1 AND user_id = $2)",
    )
    .bind(data.habit_id)
    .bind(user.user_id)
    .fetch_one(&pool)
    .await
    .map_err(|e| {
        eprintln!("Could not check habit ownership: {e}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if !owns_habit {
        return Err(StatusCode::FORBIDDEN);
    }

    habits_entries::save_habit_entry(
        &pool,
        user.user_id,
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
    Extension(user): Extension<AuthenticatedUser>,
) -> Result<Json<profiles::Profile>, StatusCode> {
    profiles::get_profile(&pool, user.user_id)
        .await
        .map_err(|e| {
            eprintln!("get_profile fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
