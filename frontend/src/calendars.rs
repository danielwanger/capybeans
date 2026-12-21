

use chrono::{DateTime, Datelike, Local, NaiveDate, Utc, Weekday};
use dioxus::html::{desc, tr};
use dioxus::{logger::tracing, prelude::*};
use dioxus_free_icons::Icon;
use dioxus_free_icons::icons::ld_icons::{LdBriefcaseBusiness, LdBriefcaseMedical, LdCake, LdLibraryBig, LdPartyPopper, LdPlane, LdSparkles, LdStar};
use serde::Deserialize;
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
pub struct CalendarNote {
    pub id: i64,
    pub date: NaiveDate,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub recurring_yearly: bool,
}

impl CalendarNote {
    /// Notizen die nur an dem Tag aktiv sind (Geburtstage) jedes Jahr
    pub fn occurs_on(&self, day: NaiveDate) -> bool {
        if !self.recurring_yearly {
            self.date == day
        } else {
            match self.date.with_year(day.year()) {
                Some(this_year) => this_year == day,
                None => day.month() == 2 && day.day() == 28, // 29.02 nicht im Schaltjahr
            }
        }
    }
}

// später inhalt für Post-anfrag
#[derive(Debug, Clone, PartialEq)]
pub struct NewNote{
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub recurring_yearly: bool,
}
const NOTE_ICONS: [&str; 8] =[
    "cake", "star", "sparkles", "party-popper", "plane", 
    "briefcase-medical", "library-big",  "briefcase-business"
];

#[component]
fn NoteIcon(name: String, size: u32) ->Element {
    let s = Some(size) ;
    match name.as_str() {
        "cake" => rsx! {Icon { icon: LdCake, width: s, height: s}},
        "star" => rsx! {Icon { icon: LdStar, width: s, height: s}},
        "sparkles" => rsx! {Icon { icon: LdSparkles, width: s, height: s}},
        "party-popper" => rsx! {Icon {icon: LdPartyPopper, width: s, height: s}},
        "plane" => rsx! {Icon {icon: LdPlane, width: s, height: s}},
        "briefcase-medical" => rsx! {Icon {icon: LdBriefcaseMedical, width: s, height: s}},
        "library-big" => rsx! {Icon {icon: LdLibraryBig, width: s, height: s}},
        "briefcase-business" => rsx! {Icon {icon: LdBriefcaseBusiness, width: s, height: s}},
        _ => rsx! {},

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
    
    let mut notes = use_signal(|| Vec::<CalendarNote>::new());
    let mut next_id = use_signal(|| 1_i64); // später gibt Datenbank die id 
    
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
                        Some(date) => {
                            let day_notes: Vec<CalendarNote> = notes.read().iter().filter(|n| n.occurs_on(date)).cloned().collect();
                                               
                            rsx! {
                                div {
                                    key: "{date}",
                                    class: if date == today { "calendar-day today"}
                                    else{"calendar-day"},
                                    
                                    onclick: move |_| selected_day.set(Some(date)),
                                    span { "{date.day()}"}
                                    
                                    for note in day_notes {
                                        span {
                                            key: "{note.id}",
                                            class: {"calendar-note"},
                                            title { "note.title" }, // Kurzinfo mit Titel

                                            if let Some(icon) = note.icon {
                                                NoteIcon { name: icon, size: 20 }
                                            }
                                            // Titel als text
                                            "{note.title}"
                                        }
                                    }
                                    
                                    
                                }
                            }
                        }
                        
                        None => rsx! {
                            div { key: "empty-{i}", class: "calendar-day empty" }
                        },
                    }
                }

            }

        }
        // um Tag anzuklicken
        if let Some(day) = selected_day() {
            NotePopup {
                date: day,
                // die Notizen des Tages
                existing: notes.read().iter().filter(|n| n.occurs_on(day)).cloned().collect::<Vec<_>>(),
                on_save: move |new: NewNote| {
                    let id = next_id();
                    next_id.set(id + 1);
                    notes.write().push(CalendarNote { 
                        id, 
                        date: day, 
                        title: new.title, 
                        description: new.description, 
                        icon: new.icon, 
                        recurring_yearly: new.recurring_yearly,
                    });
                },
                
                on_delete: move |id: i64| {
                    notes.write().retain(|n| n.id != id);
                },

                on_close: move |_| selected_day.set(None),
            }
        }
    }
}

#[component]
fn NotePopup(
    date: NaiveDate, 
    on_save: EventHandler<NewNote>, 
    on_close: EventHandler<()>,
    existing: Vec<CalendarNote>,
    on_delete: EventHandler<i64>,
) -> Element {
        let mut title = use_signal(String::new);
        let mut description = use_signal(String::new);
        let mut icon = use_signal(|| None::<String>);
        let mut yearly = use_signal(||false);
        
        rsx! {
            Popup { 
                title: date.format("%d.%m.%Y").to_string(),
                on_close,

                if !existing.is_empty() {
                    ul { class: "note-list", 
               
                        for note in existing {
                            li {
                                key: "{note.id}",
                                class: "note-item",

                                span { 
                                    class: "note-item-icon",
                                       if let Some(icon) = note.icon {
                                        NoteIcon { name: icon, size: 20 }
                                    }
                                }

                                div { 
                                    class: "note-item-text",
                                    strong { "{note.title}"}
                                    if note.recurring_yearly {
                                        span { 
                                            class: "note-item-tag", "every year",
                                         }

                                        if let Some(d) = &note.description {
                                            p { "{d}" }
                                        }
                                    }                  
                                    // zum Löschen
                                    button { 
                                        class: "note-item-delete",
                                        r#type: "button",
                                        "aria-label": "Delete note",
                                        onclick: move |_| on_delete.call(note.id),
                                        "✕"

                                     }         
                                } 
                            },
                        }
                    }
                }

                
                       
                      


                form {
                    class: "popup-form",
                    onsubmit: move |e| {
                        e.prevent_default(); // Seite nicht neu laden somit bleibt aktuell gespeichert
                        let text = title().trim().to_string();
                        let desc = description().trim().to_string();
                        
                        if text.is_empty() {
                            return;
                        }
                        on_save.call(NewNote { 
                            title: text, 
                            description: (!desc.is_empty()).then_some(desc), 
                            icon: icon(), 
                            recurring_yearly: yearly(), 
                        });
                        on_close.call(()); 
                    },

                    label { r#for: "note-title", "Title" }
                    input { 
                        id: "note-title",
                        r#type: "text",
                        placeholder: "e.g. Birthday",
                        value: "{title}",
                        oninput: move |e| title.set(e.value()),
                    }

                    label { r#for: "note-description", "Description (optional)" }
                    textarea {  
                        id: "note-description",
                        rows: "3",
                        placeholder: "Description for notes ...",
                        value: "{description}",
                        oninput: move |e| description.set(e.value()),
                    }
                     
                    label { class: "popup-checkbox", 
                        input { 
                            r#type: "checkbox",
                            checked: yearly(),
                            onchange: move |e| yearly.set(e.checked()),
                        }
                        "Repeat every year (e.g. Birthday)"
                    }

                    label { "Icon (optionl)" }
                    div { 
                        class: "icon-picker",
                        for name in NOTE_ICONS {
                            button { 
                                key: "{name}",
                                r#type: "button", // aktuell wichtig sonst wird das formular abgeschickt
                                class: if icon().as_deref() == Some(name) {"icon-option selected"} 
                                else {"icon-option"},
                                onclick: move |_| {
                                    if icon().as_deref() == Some(name){
                                        icon.set(None);
                                    } else {
                                        icon.set(Some(name.to_string()));
                                    }
                                    
                                },
                                NoteIcon { name: name.to_string(), size: 20 }
                             }
                        }
                     }
                    

                    div { 
                        class: "popup-actions",
                        button { 
                            class: "secondary-button",
                            r#type: "button",
                            onclick: move |_| on_close.call(()),
                            "Cancel"
                         }
                         button { 
                            class: "primary-button", 
                            r#type: "submit", "Save Note"
                          }
                     }

                }
             }
        }
    
}
