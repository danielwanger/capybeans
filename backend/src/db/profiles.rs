use crate::rewards;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(sqlx::FromRow, Serialize, Deserialize, Debug)]
pub struct Profile {
    pub id: Uuid,
    pub display_name: Option<String>,
    pub timezone: String,
    pub created_at: DateTime<Utc>,
    pub email: Option<String>,
    pub beans: i32,
    pub level: i32,
    pub birth_date: Option<NaiveDate>,
}

// Option, weil es theoretisch für den User kein Profil geben kann
pub async fn get_profile(pool: &PgPool, user_id: Uuid) -> Result<Option<Profile>, sqlx::Error> {
    sqlx::query_as::<_, Profile>(
        "SELECT p.*, u.email
         FROM public.profiles p
         JOIN auth.users u ON u.id = p.id
         WHERE p.id = $1",
    )
    .bind(user_id)
    // fetch_optional returned entweder Some oder None
    .fetch_optional(pool)
    .await
}

// Bohnen Abfrage vom Profil
async fn get_profile_beans(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
) -> Result<i32, sqlx::Error> {
    let current_beans = sqlx::query_scalar::<_, i32>(
        "SELECT beans
            FROM public.profiles
            WHERE id = $1
            FOR UPDATE",
    )
    .bind(user_id)
    .fetch_one(&mut **tx)
    .await?;

    Ok(current_beans)
}

// Aktualisiert Bean- und Level-Stand
pub async fn add_beans_to_profile(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    bean_change: i32,
) -> Result<(bool, bool), sqlx::Error> {
    let current_beans = get_profile_beans(tx, user_id).await?;
    let current_level = rewards::calculate_level(current_beans);

    let new_beans = rewards::add_beans(current_beans, bean_change);
    let new_level = rewards::calculate_level(new_beans);

    let leveled_up = new_level > current_level;
    let leveled_down = new_level < current_level;

    sqlx::query(
        "UPDATE public.profiles
            SET beans = $1, level = $2
            WHERE id = $3",
    )
    .bind(new_beans)
    .bind(new_level)
    .bind(user_id)
    .execute(&mut **tx)
    .await?;

    Ok((leveled_up, leveled_down))
}
