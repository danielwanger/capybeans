use dioxus::prelude::*;
use serde::Deserialize;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Habit {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[component]
pub fn HabitTracker() -> Element {
    
    // Autor: Luise
    // Lädt Habits vom Backend und sendet HTTP-Anfrage an das Backend
    let habits = use_resource(move || async move {
        let response = reqwest::get(
            "http://127.0.0.1:3000/api/habits?user_id=f5e38787-7b80-44cd-94e8-0b0a7c8632ff",
        )
        .await
        .map_err(|e| format!("Anfrage fehlgeschlagen: {e}"))?;

        // Überprüft, ob der Server geantwortet hat
        let response = response
            .error_for_status()
            .map_err(|e| format!("Serverfehler: {e}"))?;

        // Umwandlung in JSON
        let habits: Vec<Habit> = response
            .json()
            .await
            .map_err(|e| format!("JSON konnte nicht gelesen werden: {e}"))?;

        // Gibt die Habits zurück bei Erfolg
        Ok::<Vec<Habit>, String>(habits)
    });

        // Erstellt Kopie (wegen Ownership)
        let habits_data = habits.read().clone();

    rsx! {
        h2 {"Add a Habit"}
        
        match habits_data {
            Some(Ok(habits)) => rsx! {
                //Gibt die Habits aus
                for habit in habits {
                    div {
                        h3 { "{habit.name}" }
                        p {
                            "{habit.description.as_deref().unwrap_or(\"Keine Beschreibung\")}"
                        }
                    }
                }
            },

            Some(Err(error)) => rsx! {
                p { "Fehler beim Laden: {error}" }
            },

            None => rsx! {
                p { "Habits werden geladen..." }
            }
        }
    }
}
