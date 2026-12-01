//  Autor: Luise
use dioxus::prelude::*;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Deserialize;

// API-Konfiguration
const API-URL: &str = "http://127.0.0.1:3000/api/habits";
const TEST_USER_ID: &str = "f5e38787-7b80-44cd-94e8-0b0a7c8632ff";

#[derive(Debug, Clone, Deserialize)]
struct Habit {
    id: String,
    user_id: String,
    name: String,
    description: Option<String>,
    created_at: DateTime<Utc>,
}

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

// Autor: Divjot
#[derive (Clone, PartialEq)]
enum AppState {
    Dashboard,
    HabitTracker,
    Settings,
    Kalendar,
    ToDo,
}

// Autor: Luise
// Startet Dioxus-Anwendung
fn main() {
    dioxus::launch(habit_tracker);
}

// Hauptkomponente der Benutzeroberfläche
pub fn habit_tracker() -> Element {

    // Autor: Divjot
    let mut app_state = use_signal (|| AppState :: Dashboard);

    // Autor: Luise
    // Lädt Habits vom Backend und sendet HTTP-Anfrage an das Backend
    let habits = use_resource(move || async move {
        let url = format!("{API_URL}?user_id={TEST_USER_ID}");

        // HTTP-Anfrage an das Backend senden
        let response = reqwest::get(&url)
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
        // bindet assets ein
        document::Link {
            rel: "stylesheet",
            href: asset!("/assets/main.css")
        }

        h1 {
            "Habit Tracker"
        }

        // Autor: Divjot
        // Navigation
        nav {
            button {
                onclick: move |_| {
                    app_state.set(AppState :: Dashboard);
                },
                "Dashboard"
            }
            
            button {
                onclick: move |_| {
                    app_state.set(AppState :: HabitTracker);
                },
                "Habit Tracker"
            }

            button {
                onclick: move |_| {
                    app_state.set(AppState :: Kalendar);
                },
                "Calendar"
            }

            button {
                onclick: move |_| {
                    app_state.set(AppState :: ToDo);
                },
                "ToDo"
            }

            button {
                onclick: move |_| {
                    app_state.set(AppState :: Settings);
                },
                "Settings"
            }
        }
        
        // Autor: Luise
        div {
            class: "content",

            // Autor: Divjot
            match app_state() {

                AppState :: Dashboard => rsx! {
                    h2 {"Dashboard"}
                    p {"Complete view of HabitTracker"}
                },
                
                // Autor: Luise
                AppState :: HabitTracker => rsx! {
                    h2 {"Add a Habit"}
                    
                    match habits_data {
                        Some(Ok(habits)) => rsx! {
                            //Ladet Habits und gibt sie aus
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
                },

                AppState :: Settings => rsx! {
                    h2 {"Settings"}
                    p {"Capybara will help you"}
                },

                AppState :: Kalendar => rsx! {
                    h2 {"Kalendar"}
                    p {"Kalendar will be shown"}
                },

                AppState :: ToDo => rsx! {
                    h2 {"ToDo"}
                    p {"Capybara will help you add ToDo"}
                }
            }
        }
    }
} 