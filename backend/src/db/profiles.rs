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
