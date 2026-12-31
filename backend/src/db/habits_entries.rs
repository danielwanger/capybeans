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

#[derive(Serialize, Deserialize, Debug)]
pub struct HabitEntryResponse {
    pub entry: HabitEntry,
    pub leveled_up: bool,
    pub leveled_down: bool,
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
) -> Result<HabitEntryResponse, sqlx::Error> {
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

    let bean_change = calculate_bean_change(previous_completed, completed);

    let mut leveled_up = false;
    let mut leveled_down = false;

    if bean_change != 0 {
        (leveled_up, leveled_down) = add_beans_to_profile(&mut tx, user_id, bean_change).await?;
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

    Ok(HabitEntryResponse {
        entry: saved_entry,
        leveled_up,
        leveled_down,
    })
}

fn calculate_bean_change(previous_completed: Option<bool>, completed: bool) -> i32 {
    match (previous_completed, completed) {
        (None, true) | (Some(false), true) => rewards::beans_for_completed_habit(),
        (Some(true), false) => -rewards::beans_for_completed_habit(),
        _ => 0,
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_bean_change() {
        assert_eq!(calculate_bean_change(None, true), 3);
        assert_eq!(calculate_bean_change(Some(false), true), 3);
        assert_eq!(calculate_bean_change(Some(true), false), -3);
        assert_eq!(calculate_bean_change(Some(true), true), 0);
        assert_eq!(calculate_bean_change(Some(false), false), 0);
        assert_eq!(calculate_bean_change(None, false), 0);
    }
}
