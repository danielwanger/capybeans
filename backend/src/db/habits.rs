use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

// FromRow benötigt, um Datenbankabfrage in Struct zu mappen
#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]

pub struct Habit {
    pub id: Uuid,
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