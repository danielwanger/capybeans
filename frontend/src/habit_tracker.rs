use chrono::{DateTime, Utc};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

const API_URL: &str = "http://127.0.0.1:3000/api/habits";
const API_URL_ENTRY: &str = "http://127.0.0.1:3000/api/habits_entries";
const USER_ID: &str = "f5e38787-7b80-44cd-94e8-0b0a7c8632ff";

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
    user_id: String,
    name: String,
    description: Option<String>,
}

// Create one habit for the configured user.
 async fn create_habit(name: String, description: Option<String>) -> Result<Habit, String> {
    let payload = CreateHabitRequest {
        user_id: USER_ID.to_string(),
        name,
        description,
    };

    let response = reqwest::Client::new()
        .post(API_URL_ENTRY)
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

#[component]
pub fn HabitTracker() -> Element {
    let mut show_pop = use_signal(|| false);
    let mut habit_name = use_signal(String::new);
    let mut habit_description = use_signal(String::new);
    let mut save_error = use_signal(|| None::<String>);
    let mut is_saving = use_signal(|| false);
    let mut refresh_habits = use_signal(|| 0_u32);

    // Autor: Luise
    // Lädt Habits vom Backend und sendet HTTP-Anfrage an das Backend
    let habits = use_resource(move || async move {
        let response = reqwest::get(
           format!("{API_URL}?user_id={USER_ID}")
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

    // habit list is defined separately so the match returns an Element.
    let habit_list = match habits_data {
        Some(Ok(habits)) if habits.is_empty() => rsx! {
            div {
                class: "empty-habits",
                p { "You haven't added any habits yet." }
                p { "Select \"+ Add a Habit\" to create your first habit." }
            }
        },
            Some(Ok(habits)) => rsx! {
                //Gibt die Habits aus
                div {
                    class: "habit-list",
                    for habit in habits {
                        article {
                            class: "habit-card",
                            h3 { "{habit.name}" }
                            p {
                                "{habit.description.as_deref().unwrap_or(\"Keine Beschreibung\")}"
                            }
                        }
                    }
                }
            },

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
                    "+ Add a Habit"
                }
            }

            {habit_list}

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
                                "×"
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

                                        spawn(async move {
                                            match create_habit(name, description).await {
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
