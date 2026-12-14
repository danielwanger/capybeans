use chrono::{Datelike, Months, NaiveDate};



/// Prüft Monat und gitbt den 1. Tag diesen Monats aus
fn first_of_month(year: i32, month: u32) -> Result<NaiveDate, String> {
    NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| format!("Expected month value between 1 and 12, got {month}"))
}

///Monat prüfen und den nächsten Monat berechnen
pub fn next_months(year: i32, month: u32) -> Result<(i32, u32), String> {
   let next = first_of_month(year, month)?
        .checked_add_months(Months::new(1))
        .ok_or("Date out of range")?;
    Ok((next.year(), next.month()))
}
///Monat prüfen und vorherigen monat berechnen 
pub fn previous_months(year: i32, month: u32) -> Result<(i32, u32), String> {
    let prev = first_of_month(year, month)?
        .checked_sub_months(Months::new(1))
        .ok_or("Date out of range")?;
    Ok((prev.year(), prev.month()))
}

/// Berechnet die Anzahl der Tage anhand von funtion next_months und NaiveDate
pub fn days_in_month(year: i32, month: u32) -> Result<u32, String> {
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
/// Berechnet den ersten Wochentag des Monats
pub fn first_weekday(year: i32, month: u32) -> Result<u32, String> {
    let first_day = NaiveDate::from_ymd_opt(year, month, 1)
        .ok_or_else(|| format!("Invalid date for first day of month: {}-{}", year, month))?;
    Ok(first_day.weekday().num_days_from_monday()) // Methode. (von chrono) beginnt wie array mit 0 (Montag = 0, Dienstag = 1, ...)
}

/// Generiert die Tage des Kalenders für einen bestimmten Monat und Jahr + leere Felder im Monatsanfang und -ende, um die Woche zu vervollständigen
pub fn generate_calendar_days(year: i32, month: u32) -> Result<Vec<Option<u32>>, String> {
    let days = days_in_month(year, month)?;
    let first_weekday = first_weekday(year, month)?;
    let mut calendar_days = vec![None; first_weekday as usize];
    for day in 1..=days {
        calendar_days.push(Some(day));
    }

    let mut calendar_days_free = if (calendar_days.len() % 7) > 0 {
        7 - (calendar_days.len() % 7)
    } else {
        0 // 0 lere felder mit genau 5 Wochen (wenn 35 mod 7 = 5 Rest 0) 
    }; // die while schleife arbeitet die leeren Felder ab, bis alle leeren felder hinzugefügt sind
    while calendar_days_free > 0 {
        calendar_days_free -= 1;
        calendar_days.push(None);
    }

    Ok(calendar_days)
}


