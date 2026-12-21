use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

// FromRow benötigt, um Datenbankabfrage in Struct zu mappen
#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]

pub struct Habit {
    pub id: i64,
    pub user_id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

// asynchrone Funktion, die einen Vektor mit allen Gewohnheiten ausspuckt pro User
pub async fn list_habits(pool: &PgPool, user_id: Uuid) -> Result<Vec<Habit>, sqlx::Error> {
    sqlx::query_as::<_, Habit>(
        "SELECT *
         FROM public.habits
         WHERE user_id = $1 
         ORDER BY created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn create_habit(
    pool: &PgPool, // Pool wird ausgeliehen
    user_id: Uuid,
    name: String,
    description: Option<String>,
) -> Result<Habit, sqlx::Error> {
    sqlx::query_as::<_, Habit>(
        "INSERT INTO public.habits (user_id, name, description)
        VALUES ($1, $2, $3)
        RETURNING *",
    )
    .bind(user_id) // $1
    .bind(name) // $2
    .bind(description.unwrap_or_default()) // $3
    .fetch_one(pool) // erwartet nur eine Zeile
    .await
}
