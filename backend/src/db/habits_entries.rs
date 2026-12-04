use chrono::{DateTime, Utc, naive};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]
pub struct HabitEntry {
    pub id: Uuid,
    pub user_id: Uuid,
    pub habit_id: Uuid,
    pub entry_date: naive::NaiveDate,
    pub created_at: DateTime<Utc>,
    pub completed: bool,
}

// asynchrone Funktion, die einen Vektor mit allen HabitEntries ausspuckt pro User
pub async fn list_habit_entries(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<HabitEntry>, sqlx::Error> {
    sqlx::query_as::<_, HabitEntry>(
        "SELECT *
         FROM public.habits_entries
         WHERE user_id = $1
         ORDER BY entry_date",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}
