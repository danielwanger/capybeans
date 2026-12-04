use std::array;
use chrono::{Datelike, NaiveDate};
use ::chrono::NaiveDate;
use dioxus::html::option;
use sqlx::types::chrono;

///Monat prüfen und den nächsten Monat berechnen
fn next_months(year: i32, month: u32) -> Result<(i32, u32), String> {
    if month >= 1 && month < 12 {
        Ok((year, month + 1))
    } else if month == 12 {
        Ok((year + 1, 1))
    } else {
        Err(format!(
            "Expected month value between 1 and 12, got {}",
            month
        ))
    }
}
/// Berechnet die Anzahl der Tage anhand von funtion next_months und NaiveDate
fn days_in_month(year: i32, month: u32) -> Result<u32, String> {
// Monat prüfen
    let (next_year, next_month) = next_months(year, month)?;
    // Datum für den ersten Tag des nächsten Monats erstellen
    let first_of_next_month = NaiveDate::from_ymd_opt(next_year, next_month, 1)
            .ok_or_else(|| format!("Invalid date for next month: {}-{}", next_year, next_month))?;
    // Einen Tag zurückgehen, um den letzten Tag des aktuellen Monats zu erhalten    
    let last_day_of_current_month = first_of_next_month.pred_opt().ok_or_else(|| {
            format!(
                "Could not find the last day of the current month: {}-{}",
                year, month
            )
        })?;
        Ok(last_day_of_current_month.day())
    
}





    
      
    
    }

    
}