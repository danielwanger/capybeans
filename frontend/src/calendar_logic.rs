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
///Monat prüfen und vorherigen monat berechnen (Jahreswechsel mit checked-add-& sub-month berechnet über chrono)
pub fn previous_months(year: i32, month: u32) -> Result<(i32, u32), String> {
    let prev = first_of_month(year, month)?
        .checked_sub_months(Months::new(1))
        .ok_or("Date out of range")?;
    Ok((prev.year(), prev.month()))
}

/// Berechnet die Anzahl der Tage anhand von funtion first_of_months und nutzt dafür num_days_in_month
pub fn days_in_month(year: i32, month: u32) -> Result<u32, String> {
    Ok(first_of_month(year, month)?.num_days_in_month() as u32)
}
/// Berechnet den ersten Wochentag des Monats
pub fn first_weekday(year: i32, month: u32) -> Result<u32, String> {
    Ok(first_of_month(year, month)?
        .weekday()
        .num_days_from_monday()) // Methode. (von chrono) beginnt wie array mit 0 (Montag = 0, Dienstag = 1, ...)
}

/// Generiert die Tage des Kalenders für einen bestimmten Monat und Jahr + leere Felder im Monatsanfang und -ende, um die Woche zu vervollständigen
pub fn generate_calendar_days(year: i32, month: u32) -> Result<Vec<Option<u32>>, String> {
    let mut calendar_days = vec![None; first_weekday(year, month)? as usize];
    calendar_days.extend((1..=days_in_month(year, month)?).map(Some));

    let full_weeks = calendar_days.len().div_ceil(7) * 7; // durch 7 teilen + aufrunden (Wochenzeilen) -> *7= Wochenfelder
    calendar_days.resize(full_weeks, None); // Wochenfelder mit leeren feldern auffüllen

    Ok(calendar_days)
}
