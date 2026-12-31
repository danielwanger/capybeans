use serde::Deserialize;

const STREAK_URL: &str = "http://127.0.0.1:3000/api/streaks";

#[derive(Debug, Clone, Deserialize)]
pub struct StreakData {
    pub current_streak: i32,
}

/// Lädt Streak-Daten vom Backend, Fehler auf jeder Ebene des Requests
pub async fn load_streak(user_id: &str) -> Result<StreakData, String> {
    let url = format!("{STREAK_URL}?user_id={user_id}");

    reqwest::get(&url)
        .await
        .map_err(|e| format!("Request failed: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Server error: {e}"))?
        .json::<StreakData>()
        .await
        .map_err(|e| format!("Could not read JSON: {e:?}"))
}
