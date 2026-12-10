use chrono::{DateTime, Local, NaiveDate, Utc};
use dioxus::prelude::*;
use serde::Deserialize;

const PROFILE_URL: &str = "http://127.0.0.1:3000/api/profiles";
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

// Gibt den ersten Buchstaben des Usernamen zurück
fn get_initial(name: &str) -> char {
    name.chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .next()
        .unwrap_or('?')
}

#[component]
pub fn Profile() -> Element {
    let profile = use_resource(load_profile);
    // Kopie, damit nicht auf geliehenen Daten arbeiten (siehe Ownership)
    let profile_data = profile.read().clone();

    let p = match profile_data {
        Some(Ok(p)) => p,
        Some(Err(error)) => return rsx! { p { "Fehler beim Laden: {error}" } },
        None => return rsx! { p { "Profil wird geladen..." } },
    };

    // Werte für rsx-Teil vorbereiten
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
                h3 { "{name}" }
                p { "Level {p.level}" }
                p { "Mitglied seit {member_since}" }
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
            p { "Beans: {p.beans}" }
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
