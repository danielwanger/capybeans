mod calendar_logic;
mod calendars;
mod habit_tracker;
mod profile;
mod pop_up_module;

//  Autor: Luise
use crate::calendars::Calendar;
use chrono::{DateTime, Utc};
use dioxus::prelude::*;
use habit_tracker::HabitTracker;
use profile::Profile;
use serde::Deserialize;
use uuid::Uuid;

// API-Konfiguration
const API_URL: &str = "http://127.0.0.1:3000/api/habits";
const TEST_USER_ID: &str = "f5e38787-7b80-44cd-94e8-0b0a7c8632ff";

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
            "CapyBeans"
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
                    Calendar {}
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
