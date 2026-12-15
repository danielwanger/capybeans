use chrono::{DateTime, Datelike, Local, NaiveDate, Utc, Weekday};
use dioxus::html::option::selected;
use dioxus::{logger::tracing, prelude::*};
use serde::Deserialize;
use sqlx::encode::IsNull::No;
use uuid::Uuid;

use crate::calendar_logic::{generate_calendar_days, next_months, previous_months};
use crate::pop_up_module::Popup;

#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
struct CalendarEvent {
    id: i64,
    user_id: Uuid,
    title: String,
    description: Option<String>,
    starts_at: DateTime<Utc>,
    ends_at: DateTime<Utc>,
    all_day: bool,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NoteKind {
    Note,
    Birthday,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalendarNote {
    pub date: NaiveDate,
    pub title: String,
    pub description: Option<String>,
    pub kind: NoteKind,
}

impl CalendarNote {
    /// Notizen die nur an dem Tag aktiv sind (Geburtstage) jedes Jahr
    pub fn occurs_on(&self, day: NaiveDate) -> bool {
        match self.kind {
            NoteKind::Note => self.date == day,
            NoteKind::Birthday => match self.date.with_year(day.year()) {
                Some(this_year) => this_year == day,
                None => day.month() == 2 && day.day() == 28 // 29.02 nicht im Schaltjahr
                
            }
            
        }
        
    }
}

#[allow(non_snake_case)]
#[component]
pub fn Calendar() -> Element {
    let today = Local::now().date_naive();
    
     // use_signal dient zum Monatswechsel für die aktuelle ansicht
    let mut shown = use_signal(|| (today.year(), today.month()));

    // angeklickter Tag -> Pop-up ist offen
    let mut selected_day = use_signal(|| None::<NaiveDate>);
    let mut notes = use_signal(Vec:: <CalendarNote>::new);

    let (year, month) = shown();
    let current_month = year == today.year() && month == today.month();



    // Monatsname + Jahr (Dezember 2026)
    let month_name = NaiveDate::from_ymd_opt(year, month, 1)
        .map(|d| d.format("%B %Y").to_string())
        .unwrap_or_default(); 

    let calendar_days = generate_calendar_days(year, month).unwrap_or_else(|err| {
            tracing::error!("Error generating calendar days: {err}");
            Vec::new()
        });

    // chrono kann Wochentage selbst als Text ausgeben (Mo-So)
    let weekdays = std::iter::successors(Some(Weekday::Mon), |w| Some(w.succ())).take(7);

    rsx! {

         div { class: "calendar",
            
            // Kopfzeile [<Monatsname>] [Today]
            div { class: "calendar-header",
                div {}
                div { class: "calendar-nav",
                        //vergangene Monate
                        button {
                            class: "calendar-arrow",
                            "aria-label": "Previous month",
                            onclick: move |_| {
                                let (y, m) = shown();
                                match previous_months(y, m) {
                                    Ok(prev) => shown.set(prev),
                                    Err(err) => tracing::error!("Error calculating previous month: {err}")
                                    
                                }                            
                            },
                            "❮"
                    }

                    h2 { class: "calendar-title", "{month_name}" }
                                //zukünftige Monate
                    button {
                        class: "calendar-arrow",
                            "aria-label": "Next month",
                            onclick: move |_| {
                                let (y, m) = shown();
                                match next_months(y, m) {
                                    Ok(next) => shown.set(next),
                                    Err(err) => tracing::error!("Error calculating next month: {err}")
                                    
                                }                            
                            },
                            "❯"
                        }
                    }
                    button { 
                        class: "calendar-today-button",
                        disabled: current_month,
                        onclick: move |_| shown.set((today.year(), today.month())),
                        "Today"
                    }
            }
        

    // Wochentage horizontal anzeigen
           div {
            class: "calendar-weekdays",
            for weekdays in weekdays {
                div { "{weekdays}" }
                }
            }
    // Tage des Monats anzeigen mit passendem Abstand zu den Wochentagen
            div {
                class: "calendar-grid",
                for (i, day) in calendar_days.into_iter().enumerate() {
                    // aus der Zahl (10) ein echtes Datum machen
                    match day.and_then (|d| NaiveDate::from_ymd_opt(year, month, d)) {
                        Some(date) => rsx! {
                            div { 
                                key: "{date}",
                                class: if date == today { "calendar-day today"} 
                                else{"calendar-day"}, "{date.day()}"
                             },
                             onclick: move |_| selected_day.set(Some(date)),
                             span { "{date.day()}"}
                             div {
                                class: "calendar-notes",
                                for note in notes.read().iter().filter(|n| n.occurs_on(date)){
                                    span{
                                        class: "note-dot",
                                        title: "{note.title}"
                                        if note.kind == NoteKind::Birthday { "🎂"} else {"•"}
                                    }
                                }
                             }

                        },
                        None => rsx! {
                            div { key: "empty-{i}", class: "calendar-day empty" }
                        },
                    }
                }

            }

        }
    }    
}
