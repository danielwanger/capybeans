// Datelike ist ein Trait (liefert Methoden wie year(), month(), day(), weekday() für jeden Typ, der es implementiert)
use crate::auth::AuthSession;
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Utc};
use dioxus::prelude::*;
use dioxus_icons::lucide::{ArrowLeft, ArrowRight, Check, Plus, X};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

const API_URL: &str = "http://127.0.0.1:3000/api/habits";
const API_URL_ENTRY: &str = "http://127.0.0.1:3000/api/habits_entries";
// const USER_ID: &str = "f5e38787-7b80-44cd-94e8-0b0a7c8632ff";
const DAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"]; // DAYS als globales Array für den thead der Matrix
const BEANS_PER_CHECK: usize = 3;

const CAPYBARA_NORMAL: Asset = asset!("/assets/images/capybara_whole_body.png");
const CAPYBARA_FAT: Asset = asset!("/assets/images/capybara_fat.png");
const CAPYBARA_BALL: Asset = asset!("/assets/images/capybara_ball.png");

// Habits
#[derive(Debug, Clone, Deserialize, PartialEq)]
struct Habit {
    id: i64,
    user_id: String,
    name: String,
    description: Option<String>,
    created_at: DateTime<Utc>,
}
#[derive(Debug, Serialize)]
struct CreateHabitRequest {
    // user_id: String,
    name: String,
    description: Option<String>,
}

// Create one habit for the configured user.
async fn create_habit(
    access_token: String,
    name: String,
    description: Option<String>,
) -> Result<Habit, String> {
    let payload = CreateHabitRequest {
        //user_id: USER_ID.to_string(),
        name,
        description,
    };

    let response = reqwest::Client::new()
        .post(API_URL)
        .bearer_auth(access_token)
        .json(&payload)
        .send()
        .await
        .map_err(|error| format!("Could not contact the backend: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Backend returned an error: {error}"))?;

    response
        .json::<Habit>()
        .await
        .map_err(|error| format!("Could not read the created habit: {error}"))
}

// Habit entries

// Format der Antwort
#[derive(Debug, Clone, Deserialize, PartialEq)]
struct HabitEntry {
    habit_id: i64,
    entry_date: NaiveDate,
    completed: bool,
}

// Format der Anfrage
#[derive(Debug, Serialize)]
struct SaveHabitEntryRequest {
    //user_id: String,
    habit_id: i64,
    entry_date: NaiveDate,
    completed: bool,
}

fn capybara_size(checks: usize, possible: usize) -> (Asset, &'static str) {
    if possible > 0 && checks == possible {
        (CAPYBARA_BALL, "Rundes Capybara")
    } else if checks * 2 > possible {
        // wenn Checks mehr als die Hälfte der Buttons ausmacht
        (CAPYBARA_FAT, "Sattes Capybara")
    } else {
        (CAPYBARA_NORMAL, "Capybara")
    }
}

// Format der Antwort
#[derive(Debug, Deserialize)]
struct SaveHabitEntryResponse {
    leveled_up: bool,
}

// HTTP-Post Request fürs Speichern eines Eintrags (true oder false)
async fn save_entry(
    access_token: String,
    habit_id: i64,
    date: NaiveDate,
    completed: bool,
) -> Result<(), String> {
    reqwest::Client::new()
        .post(API_URL_ENTRY)
        .bearer_auth(access_token)
        .json(&SaveHabitEntryRequest {
            //user_id: USER_ID.to_string(),
            habit_id,
            entry_date: date,
            completed,
        })
        .send()
        .await
        .map_err(|e| format!("Speichern fehlgeschlagen: {e}"))?
        .error_for_status()
        .map_err(|e| format!("Serverfehler beim Speichern: {e}"))?
        .json::<SaveHabitEntryResponse>()
        .await
        .map_err(|e| format!("Antwort konnte nicht gelesen werden: {e}"))
}

// Logik der Haken in eine Funktion ausgelagert
fn toggle_entry(
    id: i64,
    date: NaiveDate,
    new_val: bool,
    mut overrides: Signal<HashMap<(i64, NaiveDate), bool>>,
    mut saving: Signal<HashSet<(i64, NaiveDate)>>,
    mut error: Signal<Option<String>>,
    mut show_level_up: Signal<bool>,
) {
    if saving.read().contains(&(id, date)) {
        // nochmaliges Prüfen
        return;
    }
    error.set(None);
    saving.write().insert((id, date)); // Button wird gesperrt
    let prev_val = overrides.write().insert((id, date), new_val); // alter Wert
    spawn(async move {
        // Aufgabe im Hintergrund
        match save_entry(id, date, new_val).await {
            Ok(response) => {
                if response.leveled_up {
                    show_level_up.set(true);
                }
            }
            Err(e) => {
                match prev_val {
                    Some(old_val) => {
                        overrides.write().insert((id, date), old_val);
                    }
                    None => {
                        overrides.write().remove(&(id, date));
                    }
                }
                error.set(Some(e));
            }
        }
        saving.write().remove(&(id, date)); // Button wird entsperrt
    });
}

#[component]
pub fn HabitTracker() -> Element {
    let session = use_context::<Signal<Option<AuthSession>>>();
    let access_token = session().map(|auth| auth.access_token);

    // Komponente als Abonnent der Signale => automatische Aktualisierung der UI bei Änderung der Signale
    // use_signal ist ein Hook, der die Komponente bei veränderten Wert neu rendert
    let mut show_pop = use_signal(|| false);
    let mut habit_name = use_signal(String::new);
    let mut habit_description = use_signal(String::new);
    let mut save_error = use_signal(|| None::<String>);
    let mut is_saving = use_signal(|| false);
    let mut refresh_habits = use_signal(|| 0_u32);

    let mut week_offset = use_signal(|| 0i64);
    // lokale Map mit Schlüssel (habit_id, date) und Wert true/false
    let overrides = use_signal(HashMap::<(i64, NaiveDate), bool>::new);
    // Zellen (habit_id, date), die gerade gespeichert werden und gesperrt sind (Schlüssel wie bei overrides)
    let saving = use_signal(HashSet::<(i64, NaiveDate)>::new);
    let error = use_signal(|| None::<String>);
    // Zelle (habit_id, date), deren Haken entfernt werden soll
    let mut confirm_uncheck = use_signal(|| None::<(i64, NaiveDate)>);

    // Montag, Sonntag
    let today = Local::now().date_naive(); // nur noch aktuelles Datum ohne Uhrzeit und Zeitzone
    let monday = today - Duration::days(today.weekday().num_days_from_monday() as i64)
        + Duration::weeks(week_offset());
    let sunday = monday + Duration::days(6);
    let week: Vec<NaiveDate> = (0..7).map(|i| monday + Duration::days(i)).collect();

    // Lädt Habits vom Backend und sendet HTTP-Anfrage an das Backend
    let habits = use_resource(move || {
        let _ = refresh_habits(); // reines Abonnieren, Wert wird verworfen
        let token = session().map(|auth| auth.access_token);
        async move {
            //let response = reqwest::get(format!("{API_URL}?user_id={USER_ID}"))
            let token = token.ok_or_else(|| "Please log in again.".to_string())?;
            let response = reqwest::Client::new()
                .get(API_URL)
                .bearer_auth(token)
                .send()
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
        }
    });

    // GET Request, JSON wird in Vec<HabitEntry> umgewandelt
    //let entries = use_resource(|| async {
    //let response = reqwest::get(format!("{API_URL_ENTRY}?user_id={USER_ID}"))
    let entries = use_resource(move || {
        let token = session().map(|auth| auth.access_token);
        async move {
            let token = token.ok_or_else(|| "Please log in again.".to_string())?;
            let response = reqwest::Client::new()
                .get(API_URL_ENTRY)
                .bearer_auth(token)
                .send()
                .await
                .map_err(|e| format!("Anfrage fehlgeschlagen: {e}"))?
                .error_for_status()
                .map_err(|e| format!("Serverfehler: {e}"))?;

            response
                .json::<Vec<HabitEntry>>()
                .await
                .map_err(|e| format!("JSON konnte nicht gelesen werden: {e}"))
        }
    });

    // Map mit Schlüssel (habit_id, date) und Wert true/false für direkten Zugriff
    let server: HashMap<(i64, NaiveDate), bool> = match &*entries.read() {
        //returned einen Guard, auf dessen Inhalt zugegriffen und ausgeliehen wird
        Some(Ok(list)) => list
            .iter()
            .map(|e| ((e.habit_id, e.entry_date), e.completed)) // in die Map kopiert
            .collect(),
        None => HashMap::new(),         // lädt noch
        Some(Err(_)) => HashMap::new(), // bei Fehler kommt Meldung (siehe unten)
    }; // Guard fällt, Ausleihe beendet

    // true, wenn Einträge erfolgreich geladen wurden
    let entries_ready = matches!(&*entries.read(), Some(Ok(_)));

    // Funktion, um zu überprüfen, ob ein Habit für ein bestimmtes Datum erledigt ist
    let is_done = |id: i64, d: NaiveDate| -> bool {
        // id und d werden kopiert
        overrides
            .read() // Map wird ausgeliehen
            .get(&(id, d)) // zuerst lokale Änderungen
            .or_else(|| server.get(&(id, d))) // erst dann Server
            .copied() // Wert wird kopiert
            .unwrap_or(false)
    };

    // Erstellt Kopie (wegen Ownership)
    let habits_data = habits.read().clone();

    // habit list is defined separately so the match returns an Element.
    let habit_list = match habits_data {
        Some(Ok(habits)) if habits.is_empty() => rsx! {
            div {
                class: "empty-habits",
                p { "You haven't added any habits yet." }
                p { "Select \"+ Add a Habit\" to create your first habit." }
            }
        },
        Some(Ok(habits)) => {
            // Gesamtanzahl der erreichten Bohnen pro Woche
            let total: usize = habits
                .iter()
                .map(|h| week.iter().filter(|d| is_done(h.id, **d)).count())
                .sum::<usize>()
                * BEANS_PER_CHECK;

            // Anzahl der Haken
            let checks = total / BEANS_PER_CHECK;
            // Anzahl der möglichen Hakens
            let possible = habits.len() * 7;
            // Tupel für jeweiliges Capybara-Bild
            let (capy_location, capy_text) = capybara_size(checks, possible);

            // Matrix
            rsx! {
            table {
                class: "matrix",
                thead {
                    tr {
                        th {
                            class: "name-col", "Meine Gewohnheiten"
                        }
                        for (i, d) in week.iter().enumerate() {
                            th {
                                class: if *d == today { "today" } else { "" },
                                "{DAYS[i]}"
                                br {}
                                small { "{d.day()}" }
                            }
                        }
                        th { "Bohnen" }
                    }
                }
                    tbody {
                        {habits.iter().map(|habit| { // äußere Schleife: Habits
                            let beans = week.iter().filter(|d| is_done(habit.id, **d)).count() * BEANS_PER_CHECK;
                            rsx! {
                                tr { key: "{habit.id}",
                                    td {
                                        class: "name-col",
                                        strong { "{habit.name}" }
                                        br {}
                                        small { "{habit.description.as_deref().unwrap_or(\"\")}" }
                                    }

                                    {week.iter().map(|d| { // innere Schleife: sieben Tage
                                        let id = habit.id;
                                        let date = *d;
                                        let on = is_done(id, date);
                                        let new_val = !on;
                                        let busy = saving.read().contains(&(id, date)); // true, wenn Zelle gerade speichert
                                        let token_for_save = access_token.clone();
                                        rsx! {
                                            td { key: "{date}",
                                                button {
                                                    class: if on { "cell on" } else { "cell" },
                                                    disabled: busy || !entries_ready,
                                                    onclick: move |_| {
                                                        if saving.read().contains(&(id, date)) { // nochmaliges Prüfen
                                                            return;
                                                        }
                                                        error.set(None);
                                                        saving.write().insert((id, date)); // Button wird gesperrt
                                                        let prev_val = overrides.write().insert((id, date), new_val);
                                                        let token = token_for_save.clone();
                                                        spawn(async move { // Aufgabe im Hintergrund
                                                            let Some(token) = token else {
                                                                error.set(Some("Please log in again.".to_string()));
                                                                saving.write().remove(&(id, date));
                                                                return;
                                                            };
                                                            if let Err(e) = save_entry(token, id, date, new_val).await {
                                                                match prev_val {
                                                                    Some(old_val) => {
                                                                        overrides.write().insert((id, date), old_val);
                                                                    }
                                                                    None => {
                                                                        overrides.write().remove(&(id,date));
                                                                    }
                                                                }
                                                                error.set(Some(e));
                                                            }
                                                            saving.write().remove(&(id, date)); // Button wird entsperrt
                                                        });
                                                    },
                                                    if on { Check { size: 16 } }
                                                }
                                            }
                                        }
                                    })}

                                    td { class: "beans", "+{beans}" }

                                }
                            }
                        })}
                    }
                }

                div {
                    class: "total",
                    span { "Deine Bohnen diese Woche:"}
                    strong { "{total}" }
                    img {
                        class: "capybara-habit-tracker",
                        src: "{capy_location}",
                        alt: "{capy_text}"
                    }
                }


            }
        }

        Some(Err(error)) => rsx! {
            p { "Fehler beim Laden: {error}" }
        },

        None => rsx! {
                p { "Habits werden geladen..." }
        },
    };

    rsx! {
        section {
            class: "habit-tracker",

            div {
                class: "habit-heading",
                div {
                    h2 { "My Habits" }
                    p { "Build routines, one day at a time." }
                }
                button {
                    class: "primary-button",
                    r#type: "button",
                    onclick: move |_| {
                        save_error.set(None);
                        show_pop.set(true);
                    },
                    Plus { size: 16 }
                    span { "Add a Habit" }
                }
            }

            // Navigation für die Woche (von Mo bis So) mit Pfeilen
            div { class: "weeknav",
                button { onclick: move |_| week_offset -= 1, ArrowLeft { size: 18 } }
                span {"{monday.format(\"%d.%m.%Y\")} - {sunday.format(\"%d.%m.%Y\")}"}
                button { onclick: move |_| week_offset += 1, ArrowRight { size: 18 } }
            }

            if let Some(e) = error() {
                p { class: "err", "{e}"}
            }

            if let Some(Err(e)) = &*entries.read() {
                p { class: "err", "Einträge konnten nicht geladen werden: {e}" }
            }

            {habit_list}

            if let Some((id, date)) = confirm_uncheck() {
                // nutzt schon vorhandene Klassen
                div {
                    class: "pop-backdrop",
                    div {
                        class: "habit-pop",
                        // für Barrierefreiheit
                        role: "dialog",
                        aria_modal: "true",
                        aria_label: "Haken entfernen",

                        div {
                            class: "pop-heading",
                            div {
                                h2 { "Haken entfernen?" }
                                p { "Soll der EIntrag vom {date.format(\"%d.%m.%Y\")} wirklich auf \"nicht erledigt\" gesetzt werden?" }
                            }
                        }

                        div {
                            class: "pop-actions",
                            button {
                                r#type: "button",
                                class: "secondary-button",
                                onclick: move |_| confirm_uncheck.set(None),
                                "Abbrechen"
                            }
                            button {
                                r#type: "button",
                                class: "primary-button",
                                onclick: move |_| {
                                    confirm_uncheck.set(None);
                                    toggle_entry(id, date, false, overrides, saving, error, show_level_up);
                                },
                                "Ja, entfernen."
                            }
                        }
                    }
                }
            }

            if show_pop() {
                div {
                    class: "pop-backdrop",
                    // Clicking inside the dialog must not close it.
                    div {
                        class: "habit-pop",
                        role: "dialog",
                        aria_modal: "true",
                        aria_label: "Create a new habit",

                        div {
                            class: "pop-heading",
                            div {
                                h2 { "Create a new habit" }
                                p { "Add a habit to your personal tracker." }
                            }
                            button {
                                class: "pop-close",
                                r#type: "button",
                                aria_label: "Close",
                                disabled: is_saving(),
                                onclick: move |_| {
                                    show_pop.set(false);
                                    save_error.set(None);
                                },
                                X { size: 18 }
                            }
                        }

                        div {
                            class: "habit-form",
                            label { r#for: "habit-name", "Habit name" }
                            input {
                                id: "habit-name",
                                r#type: "text",
                                placeholder: "e.g. Morning exercise",
                                value: "{habit_name()}",
                                maxlength: "100",
                                oninput: move |event| habit_name.set(event.value()),
                            }

                            label { r#for: "habit-description", "Description (optional)" }
                            textarea {
                                id: "habit-description",
                                placeholder: "Describe your habit...",
                                value: "{habit_description()}",
                                rows: "4",
                                maxlength: "500",
                                oninput: move |event| habit_description.set(event.value()),
                            }

                            if let Some(error) = save_error() {
                                div {
                                    class: "request-error",
                                    "{error}"
                                }
                            }

                            div {
                                class: "pop-actions",
                                button {
                                    r#type: "button",
                                    class: "secondary-button",
                                    disabled: is_saving(),
                                    onclick: move |_| {
                                        show_pop.set(false);
                                        save_error.set(None);
                                    },
                                    "Cancel"
                                }

                                button {
                                    class: "primary-button",
                                    r#type: "button",
                                    disabled: is_saving() || habit_name().trim().is_empty(),
                                    onclick: move |_| {
                                        let name = habit_name().trim().to_string();
                                        let description_text = habit_description().trim().to_string();
                                        let description = if description_text.is_empty() {
                                            None
                                        } else {
                                            Some(description_text)
                                        };

                                        if name.is_empty() {
                                            save_error.set(Some("Please enter a habit name.".to_string()));
                                            return;
                                        }

                                        is_saving.set(true);
                                        save_error.set(None);
                                        let token = access_token.clone();

                                        spawn(async move {
                                            //match create_habit(name, description).await {
                        let result = match token {
                                                Some(token) => create_habit(token, name, description).await,
                                                None => Err("Please log in again.".to_string()),
                                            };
                                            match result {
                                                Ok(_created_habit) => {
                                                    habit_name.set(String::new());
                                                    habit_description.set(String::new());
                                                    show_pop.set(false);
                                                    refresh_habits.set(refresh_habits() + 1);
                                                }
                                                Err(error) => {
                                                    save_error.set(Some(error));
                                                }
                                            }

                                            is_saving.set(false);
                                        });
                                    },
                                    if is_saving() { "Saving..." } else { "Save Habit" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
