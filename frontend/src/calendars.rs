use std::array;

use chrono::{DateTime, Utc, Weekday};
use dioxus::{html::KeyCode::W, prelude::*};
use serde::Deserialize;
use uuid::Uuid;

use crate::calendars;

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
    rsx! {

        h2 { "Calendar" }

       div {
        for name in weekday_names {


                div { "{name}" }
            }
        }

    }
}
