use crate::db::profiles::add_beans_to_profile;
use crate::rewards;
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
//Speichern sowie Aktualisierung eines bestehendes EIntrags
pub async fn save_habit_entry(
    pool: &PgPool,
    user_id: Uuid,
    habit_id: i64,
    entry_date: naive::NaiveDate,
    completed: bool,
) -> Result<HabitEntry, sqlx::Error> {
    let mut tx = pool.begin().await?;
    // Datensatz sperren für Transaktion
    sqlx::query(
        "SELECT id
        FROM public.habits
        WHERE id = $1 AND user_id = $2
        FOR UPDATE",
    )
    .bind(habit_id)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await?;

    let previous_completed = get_completion_status(&mut tx, habit_id, entry_date, user_id).await?;

    let should_award_beans = completed && previous_completed != Some(true);

    if should_award_beans {
        let beans = rewards::beans_for_completed_habit();
        add_beans_to_profile(&mut tx, user_id, beans).await?;
    }

    let saved_entry = sqlx::query_as::<_, HabitEntry>(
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
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;

    Ok(saved_entry)
}

// Completion-Status Abfrage
async fn get_completion_status(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    habit_id: i64,
    entry_date: naive::NaiveDate,
    user_id: Uuid,
) -> Result<Option<bool>, sqlx::Error> {
    let completed = sqlx::query_scalar::<_, bool>(
        "SELECT completed
        FROM public.habits_entries
        WHERE habit_id = $1 AND entry_date = $2 AND user_id = $3
        FOR UPDATE",
    )
    .bind(habit_id)
    .bind(entry_date)
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;

    Ok(completed)
}
