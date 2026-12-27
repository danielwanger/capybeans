use crate::profile_logic::{
    calculate_level, calculate_level_progress, total_beans_required_for_level,
};
use crate::stats::{Entry, count_active_days, count_completed, favourite_habit};
use chrono::{DateTime, Local, NaiveDate, Utc};
use dioxus::prelude::*;
use dioxus_icons::lucide::{Bean, CalendarDays, CircleCheck, Star};
use serde::Deserialize;

const PROFILE_URL: &str = "http://127.0.0.1:3000/api/profiles";
const ENTRIES_URL: &str = "http://127.0.0.1:3000/api/habits_entries";
const HABIT_URL: &str = "http://127.0.0.1:3000/api/habits";
// Testuser für Prod, da noch kein Login
const TEST_USER_ID: &str = "f5e38787-7b80-44cd-94e8-0b0a7c8632ff";

#[derive(Debug, Clone, Deserialize)]
struct ProfileData {
    display_name: Option<String>,
    email: Option<String>,
    timezone: String,
    beans: i32, // Platzhalter bis Belohnungssystem implementiert wird
    level: i32,
    birth_date: Option<NaiveDate>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
struct HabitName {
    id: i64,
    name: String,
}

/// Lädt Profil vom Backend, Fehler auf jeder Ebene des Requests
async fn load_profile() -> Result<ProfileData, String> {
    let url = format!("{PROFILE_URL}?user_id={TEST_USER_ID}");

    reqwest::get(&url)
        .await
        .map_err(|e| format!("Anfrage fehlgeschlagen: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Serverfehler: {e}"))?
        .json::<ProfileData>()
        .await
        .map_err(|e| format!("JSON konnte nicht gelesen werden: {e:?}"))
}

/// Lädt Habiteinträge vom Backend
async fn load_entries() -> Result<Vec<Entry>, String> {
    let url = format!("{ENTRIES_URL}?user_id={TEST_USER_ID}");

    reqwest::get(&url)
        .await
        .map_err(|e| format!("Anfrage fehlgeschlagen: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Serverfehler: {e}"))?
        .json::<Vec<Entry>>()
        .await
        .map_err(|e| format!("JSON konnte nicht gelesen werden: {e:?}"))
}

async fn load_habits() -> Result<Vec<HabitName>, String> {
    let url = format!("{HABIT_URL}?user_id={TEST_USER_ID}");

    reqwest::get(&url)
        .await
        .map_err(|e| format!("Anfrage fehlgeschlagen: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Serverfehler: {e}"))?
        .json::<Vec<HabitName>>()
        .await
        .map_err(|e| format!("JSON konnte nicht gelesen werden: {e:?}"))
}

/// Gibt den ersten Buchstaben des Usernamen zurück
fn get_initial(name: &str) -> char {
    name.chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .next()
        .unwrap_or('?')
}

#[component]
fn StatTile(icon: Element, label: String, value: String) -> Element {
    rsx! {
        div {
            class: "stat-tile",
            span { {icon} }
            strong { class: "stat-value", " {value}" }
            small { "{label}" }
        }
    }
}

#[component]
pub fn Profile(mut show_level_up: Signal<bool>) -> Element {
    let profile = use_resource(load_profile);
    let entries = use_resource(load_entries);
    let habits = use_resource(load_habits);

    // Kopie, damit nicht auf geliehenen Daten arbeiten (siehe Ownership)
    let profile_data = profile.read().clone();

    let p = match profile_data {
        Some(Ok(p)) => p,
        Some(Err(error)) => return rsx! { p { "Fehler beim Laden: {error}" } },
        None => return rsx! { p { "Profil wird geladen..." } },
    };

    //Levelberechnung
    let level = calculate_level(p.beans);
    let progress = calculate_level_progress(p.beans);
    let progress_percent = progress * 100.0;

    // Profilwerte für rsx-Teil vorbereiten
    let name = p.display_name.unwrap_or_else(|| "Ohne Namen".to_string());
    let initial = get_initial(name.as_str());
    let email = p.email.unwrap_or_else(|| "-".to_string());
    let member_since = p.created_at.format("%d.%m.%Y").to_string();
    let birthday = p
        .birth_date
        .map(|d| d.format("%d.%m.%Y").to_string())
        .unwrap_or_else(|| "-".to_string());
    let age = p
        .birth_date
        .and_then(|d| Local::now().date_naive().years_since(d));

    let today = Local::now().date_naive();
    let (active_days, completed_habits) = match &*entries.read() {
        Some(Ok(list)) => (
            count_active_days(list, today).to_string(),
            count_completed(list, today).to_string(),
        ),
        _ => ("-".to_string(), "-".to_string()),
    };

    let favourite = match (&*entries.read(), &*habits.read()) {
        (Some(Ok(entry_list)), Some(Ok(habit_list))) => favourite_habit(entry_list, today)
            .and_then(|id| habit_list.iter().find(|habit| habit.id == id))
            .map(|habit| habit.name.clone())
            .unwrap_or_else(|| "-".to_string()),
        _ => "-".to_string(),
    };

    rsx! {
        h2 {
            "Mein Profil"
        }

        div {
            class: "profile-header",

            div {
                class: "profile-picture",
                "{initial}"
            }

            div {
                class: "profile-header-info",

                div {
                    class: "profile-name-level",
                    h3 { "{name}" }

                    span {
                        class: "level-badge",
                        "Level {p.level}"
                    }
                }

                p {
                    class: "member-since",
                    "Mitglied seit {member_since}"
                }
            }

            div {
                    class: "level-progress",

                    div {
                        class: "level-progress-info",
                        span { "Level-Fortschritt: " }
                        span {
                            title: "Dein Fortschritt zum nächsten Level",
                            "{progress_percent:.0} %"
                        }
                    }

                    div {
                        class: "level-progress-bar",
                        div {
                            class: "level-progress-fill",
                            style: "width: {progress_percent}%;"
                        }
                    }

                    div {
                        class: "level-progress-footer",
                        div {
                            span { "{p.beans}" }
                            small { "Bohnen gesammelt" }
                        }

                        div {
                            span { "{total_beans_required_for_level(level + 1)}" }
                            small { "Bohnen für Level {level + 1}" }
                        }
                    }

                    if show_level_up() {
                        div {
                            class: "level-up-animation",
                            onanimationend: move |_| show_level_up.set(false),

                            img {
                                src: asset!("/assets/images/capybara-level-up.gif"),
                                alt: "Capybara feiert den Levelaufstieg"
                            }
                        }
                    }
                }
        }

        div {
            class: "profile-info",
            p { "E-Mail: {email}" }
            p { "Geburtsdatum: {birthday}" }
            if let Some(age) = age {
                p { "Alter: {age}" }
            }
            p { "Zeitzone: {p.timezone}" }
        }

        div {
            class: "profile-stats",

            h3 {
                "Statistiken"
            }

            StatTile {
                icon: rsx! {Bean {size: 28} },
                label: "Gesammelte Bohnen",
                value: " {p.beans} "
            }
            StatTile {
                icon: rsx! {CalendarDays {size: 28} },
                label: "Aktive Tage",
                value: " {active_days} "
            }
            StatTile {
                icon: rsx! {CircleCheck {size: 28} },
                label: "Abgeschlossene Habits",
                value: " {completed_habits} "
            }
            StatTile {
                icon: rsx! {Star {size: 28} },
                label: "Lieblingshabit",
                value: " {favourite} "
            }
        }

        div {
            class: "profile-settings",

            h3 {
                "Einstellungen"
            }

            nav {
                button {
                    "Profil bearbeiten"
                }

                button {
                    "Passwort ändern"
                }

                button {
                    "Abmelden"
                }
            }
        }
    }
}
