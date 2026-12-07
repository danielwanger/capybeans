use std::array;

use chrono::{DateTime, Datelike, Local, Utc, Weekday};
use dioxus::html::g::to;
use dioxus::{html::KeyCode::W, prelude::*};
use serde::Deserialize;
use uuid::Uuid;

use crate::calendars;

use crate::calendar_logic::{days_in_month, first_weekday, generate_calendar_days, next_months};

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

fn weekday_name(weekday: Weekday) -> String {
    match weekday {
        Weekday::Mon => "Mon".to_string(),
        Weekday::Tue => "Tue".to_string(),
        Weekday::Wed => "Wed".to_string(),
        Weekday::Thu => "Thu".to_string(),
        Weekday::Fri => "Fri".to_string(),
        Weekday::Sat => "Sat".to_string(),
        Weekday::Sun => "Sun".to_string(),
    }
}

#[component]
pub fn Calendar() -> Element {
    let mut weekday = Weekday::Mon;
    let mut weekday_names = Vec::new(); // leerer Vektor für die Wochentagsnamen

    for _ in 0..7 {
        let name = weekday_name(weekday);
        weekday_names.push(name);

        weekday = weekday.succ(); // Geht zum nächsten Wochentag über
    }

    let today = Local::now().date_naive();

    let calendar_days = generate_calendar_days(today.year(), today.month()).unwrap_or_else(|err| {
        eprintln!("Error generating calendar days: {}", err);
        Vec::new()
    });

    let month_name = today.format("%B");

    rsx! {

        h2 { "{month_name} {today.year()}" }

       div {

        style: "display: grid; grid-template-columns: repeat(7, 1fr); justify-content: space-between; align-items: center; margin-bottom: 1rem;",

        for name in weekday_names {

            div { "{name}" }
            }
        }

        div {
            style: "display: grid; grid-template-columns: repeat(7, 1fr); min-height: 300px; gap: 15px;",

            for day in calendar_days {
                match day {
                    Some(d) => rsx! {
                        div {
                            "{d}"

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
