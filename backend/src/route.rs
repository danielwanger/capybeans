use crate::{
    authorization::{AuthConfig, AuthenticatedUser, require_auth},
    db::{calendar, habits, habits_entries, profiles},
};
use axum::{Extension, Json, Router, extract::State, http::StatusCode, middleware, routing::get};
use chrono::naive;
use serde::Deserialize;
use sqlx::PgPool;
//use uuid::Uuid;

//#[derive(Deserialize)]
/* struct UserQuery {
    user_id: Uuid,
} */

/*#[derive(Debug, Deserialize)]
 struct CreateHabitRequest {
    name: String,
    description: Option<String>,
}
 */
//Deserialize von JSON zu Rustfelder
#[derive(Deserialize)]
struct RequestHabitEntry {
    // user_id: Uuid, //user_id not to be used, but only JWT
    habit_id: i64,
    entry_date: naive::NaiveDate,
    completed: bool,
}

#[derive(Deserialize)]
struct RequestNewHabit {
    //    user_id: Uuid,
    name: String,
    description: Option<String>,
}

pub fn create_routes(pool: PgPool, auth: AuthConfig) -> Router {
    Router::new()
        .route("/api/habits", get(get_habits).post(new_habit))
        //.route("/api/habits", get(get_habits).post(create_habit))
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

async fn new_habit(
    State(pool): State<PgPool>,
    Extension(user): Extension<AuthenticatedUser>,
    Json(data): Json<RequestNewHabit>,
) -> Result<Json<habits::Habit>, StatusCode> {
    // Name vorher behandeln, Description ist ja optional
    let name = data.name.trim().to_string();
    if name.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    habits::create_habit(&pool, user.user_id, name, data.description)
        .await
        .map(Json)
        .map_err(|e| {
            eprintln!("create_habit fehlgeschlagen: {e}");
            StatusCode::INTERNAL_SERVER_ERROR
        })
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
) -> Result<Json<habits_entries::HabitEntryResponse>, StatusCode> {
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
