
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;


#[derive(Debug, Clone, Deserialize)]
struct CalendarEvent {
    id: Uuid,
    user_id: Uuid,
    title: String,
    description: Option<String>,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    all_day: bool,
    created_at: DateTime<Utc>,
}