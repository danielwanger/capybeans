use chrono::{DateTime, Utc, naive};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]
pub struct HabitEntry {
    pub id: i64,
    pub user_id: Uuid,
    pub habit_id: i64,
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
// Speichern sowie Aktualisierung eines bestehendes EIntrags
pub async fn save_habit_entry(
    pool: &PgPool,
    user_id: Uuid,
    habit_id: i64,
    entry_date: naive::NaiveDate,
    completed: bool,
) -> Result<HabitEntry, sqlx::Error> {
    sqlx::query_as::<_, HabitEntry>(
        "INSERT INTO public.habits_entries
            (user_id, habit_id, entry_date, completed)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (habit_id, entry_date)
         DO UPDATE SET completed = EXCLUDED.completed
         WHERE public.habits_entries.user_id = EXCLUDED.user_id
         RETURNING id, user_id, habit_id, entry_date, created_at, completed",
    )
    .bind(user_id)
    .bind(habit_id)
    .bind(entry_date)
    .bind(completed)
    //Nur ein Datensatz speichern/aktualisieren
    .fetch_one(pool)
    .await
}
