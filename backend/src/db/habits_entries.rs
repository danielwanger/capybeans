use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(sqlx::FromRow)]
pub struct HabitEntry {
    pub id: Uuid,
    pub user_id: Uuid,
    pub habit_id: Uuid,
    pub date: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub async fn list_habit_entries(pool: &PgPool, user_id: Uuid) -> Result<Vec<HabitEntry>, sqlx::Error> {
    sqlx::query_as::<_, HabitEntry>(
        "SELECT *
         FROM public.habits_entries
         WHERE user_id = $1
         ORDER BY date",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}