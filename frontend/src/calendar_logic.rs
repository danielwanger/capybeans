use chrono::{Datelike, NaiveDate};

///Monat prüfen und den nächsten Monat berechnen
pub fn next_months(year: i32, month: u32) -> Result<(i32, u32), String> {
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
///Monat prüfen und vorherigen monat berechnen 
pub fn previous_months(year: i32, month: u32) -> Result<(i32, u32), String> {
    if month > 1 && month <= 12 {
        Ok((year, month - 1))
    } else if month == 1 {
        Ok((year - 1, 12))
    } else {
        Err(format!(
            "Expected month value between 1 and 12, got {}",
            month
        ))
    }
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

// tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_next_months() {
        assert_eq!(next_months(2023, 1), Ok((2023, 2)));
        assert_eq!(next_months(2023, 12), Ok((2024, 1)));
        assert_eq!(
            next_months(2023, 0),
            Err("Expected month value between 1 and 12, got 0".into())
        );
    }

    #[test]
    fn test_days_in_month() {
        assert_eq!(days_in_month(2023, 1), Ok(31));
        assert_eq!(days_in_month(2023, 2), Ok(28));
        assert_eq!(days_in_month(2024, 2), Ok(29)); // Leap year
        assert_eq!(days_in_month(2023, 4), Ok(30));
        assert_eq!(
            days_in_month(2023, 13),
            Err("Expected month value between 1 and 12, got 13".into())
        );
    }

    #[test]
    fn test_first_weekday() {
        assert_eq!(first_weekday(2023, 1), Ok(6)); // January 1, 2023 is a Sunday
        assert_eq!(first_weekday(2023, 2), Ok(2)); // February 1, 2023 is a Wednesday
        assert_eq!(first_weekday(2024, 2), Ok(3)); // February 1, 2024 is a Thursday (leap year)
        assert_eq!(
            first_weekday(2023, 13),
            Err("Invalid date for first day of month: 2023-13".into())
        );
    }

    #[test]
    fn test_generate_calendar_days() {
        let result = generate_calendar_days(2023, 1);
        assert_eq!(
            result,
            Ok(vec![
                None,
                None,
                None,
                None,
                None,
                None,
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
                Some(6),
                Some(7),
                Some(8),
                Some(9),
                Some(10),
                Some(11),
                Some(12),
                Some(13),
                Some(14),
                Some(15),
                Some(16),
                Some(17),
                Some(18),
                Some(19),
                Some(20),
                Some(21),
                Some(22),
                Some(23),
                Some(24),
                Some(25),
                Some(26),
                Some(27),
                Some(28),
                Some(29),
                Some(30),
                Some(31),
                None,
                None,
                None,
                None,
                None
            ])
        );
    }

    #[test]
    fn test_generate_calendar_days_2() {
        let result = generate_calendar_days(2026, 12).unwrap();

        assert_eq!(result.iter().len(), 35);
        assert_eq!(result[0], None);
        assert_eq!(result[1], Some(1));
        assert_eq!(result[32], None);
        assert_eq!(result[31], Some(31));
        assert_eq!(result[34], None);
        assert_eq!(result[33], None);

        // assert!(result.is_ok());
    }
}
