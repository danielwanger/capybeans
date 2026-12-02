use crate::Habit;
use dioxus::prelude::*;

#[component]
pub fn HabitTracker(habits: Vec<Habit>) -> Element {
    rsx! {
        //Gibt die Habits aus
        for habit in habits {
            div {
                h3 { "{habit.name}" }
                p {
                    "{habit.description.as_deref().unwrap_or(\"Keine Beschreibung\")}"
                }
            }
        }
    }
}
