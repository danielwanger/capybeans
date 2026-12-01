/* eine Verbindung (für mehrere Abfragen) wird über PgPool zur Datenbank hergestellt, 
Uuid ist ein Datentyp für eindeutige IDs, 
Datum und Uhrzeit in UTC (Weltzeit) gespeichert, 
Serialize (Rust-Daten in JSON umwandeln) und
Deserialize (aus JSON in Rust-Daten zurückwandeln) werden benötigt, um Daten zwischen Frontend und Backend zu übertragen
 */

 use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};

// FromRow benötigt, um Datenbankabfrage in Struct zu mappen
#[derive(sqlx::FromRow, Serialize, Deserialize)]

// habit definiert als Rust-Attribute (Spalten in der Datenbank)
pub struct Habit {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
    
}

// asynchrone Funktion, die einen Vektor mit allen Gewohnheiten ausspuckt pro User
// filtert nach  übergebender user_id, $1 = Platzhalter für .bind()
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