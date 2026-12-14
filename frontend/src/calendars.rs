use std::iter::successors;

use chrono::{DateTime, Datelike, Local, NaiveDate, Utc, Weekday, format::Numeric::Year};
use dioxus::{prelude::*};
use serde::Deserialize;
use uuid::Uuid;

use crate::calendar_logic::{generate_calendar_days, next_months, previous_months};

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


#[allow(non_snake_case)]
#[component]
pub fn Calendar() -> Element {
    let today = Local::now().date_naive();
    
     // use_signal dient zum Monatswechsel für die aktuelle ansicht
    let mut shown = use_signal(|| (today.year(), today.month()));

    let (year, month) = shown;
    let current_month = year == today.year() && month == today.month();



    // Monatsname + Jahr (Dezember 2026)
    let month_name = NaiveDate::from_ymd_opt(year, month, 1)
        .map(|d| d.format("%B %Y").to_string())
        .unwrap_or_default(); 

    let calendar_days = generate_calendar_days(year(), month()).unwrap_or_else(|err| {
            eprintln!("Error generating calendar days: {err}");
            Vec::new()
        });

    // chrono kann Wochentage selbst als Text ausgeben (Mo-So)
    let weekdays = std::iter::successors(Some(Weekday::Mon), |w| Some(w.succ())).take(7);

    rsx! {

         div {
            display: "flex",
            justify_content: "center",
            align_items: "center",
            gap: "1rem",

           cursor: "pointer",
    //vergangene Monate
            button {
                onclick: move |_| {
                    let (year, month) = previous_months(current_date().year(), current_date().month()).unwrap_or_else(|err| {
                        eprintln!("Error calculating previous month: {}", err);
                        (current_date().year(), current_date().month())
                    });
                    *current_date.write() = chrono::NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_else(|| { // * greift auf den Wert zu 
                        eprintln!("Error creating date for previous month: {}-{}", year, month);
                        current_date()
                    });
                },
                "❮"
          }

          h2 { "{month_name}" }
    //zukünftige Monate
           button {
                onclick: move |_| {
                    let (year, month) = next_months(current_date().year(), current_date().month()).unwrap_or_else(|err| {
                        eprintln!("Error calculating next month: {}", err);
                        (current_date().year(), current_date().month())
                    });
                    *current_date.write() = chrono::NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_else(|| {
                        eprintln!("Error creating date for next month: {}-{}", year, month);
                        current_date()
                    });
                },
                "❯"
            }
        }

    // Wochentage horizontal anzeigen
           div {

            style: "display: grid; grid-template-columns: repeat(7, 1fr); justify-content: space-between; align-items: center; margin-bottom: 1rem;",

            for name in weekday_names {

                div { "{name}" }
                }
            }
    // Tage des Monats anzeigen mit passendem Abstand zu den Wochentagen
            div {
                style: "display: grid; grid-template-columns: repeat(7, 1fr); min-height: 300px; gap: 15px;",

                for day in calendar_days {
                    match day {
                        Some(d) => rsx! {
                            // Überprüft, ob der aktuelle Tag dem heutigen Datum entspricht und gibt ihn nur im aktuellen Monat aus
                            if  current_date().year() == today.year() && current_date().month() == today.month() && d == today.day() {
                            div {
                                style: "background-color: transparent; color: black;border: 1px solid black; border-radius: 8px; display: flex; align-items: center; justify-content: center;",
                                "{d}"
                            }
                        } else {
                            div {
                                style: "width: 40px; height: 40px; display: flex; align-items: center; justify-content: center;",
                                "{d}"
                            }
                        }

                        },
                        None => rsx! {
                            div { "" }
                        },
                    }
                }

            }

        }
}
