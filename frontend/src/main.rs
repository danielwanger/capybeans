//  Autor: Luise
mod habit_tracker;
mod profile;

use chrono::{DateTime, Utc};
use dioxus::prelude::*;
use habit_tracker::HabitTracker;
use profile::Profile;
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

// Autor: Divjot
#[derive(Clone, PartialEq)]
enum AppState {
    Dashboard,
    HabitTracker,
    Profile,
    Settings,
    Kalendar,
    ToDo,
}

// Autor: Luise
// Startet Dioxus-Anwendung
fn main() {
    dioxus::launch(App);
}

// Hauptkomponente der Benutzeroberfläche
pub fn App() -> Element {
    // Autor: Divjot
    let mut app_state = use_signal(|| AppState::Dashboard);
    let user = "User";

    // Autor: Luise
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
                "Kalendar"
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

            button {
                onclick: move |_| {
                    app_state.set(AppState :: Profile)
                },
                "Profile"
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
                    HabitTracker {}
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
                },

                AppState :: Profile => rsx! {
                    Profile {}
                }
            }
        }
    }
}
