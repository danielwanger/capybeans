use chrono::NaiveDate;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Entry {
    habit_id: i64,
    entry_date: NaiveDate,
    completed: bool,
}

/// Ein Eintrag zählt, wenn er abgehakt ist und nicht in der Zukunft liegt
fn is_counted(entry: &Entry, today: NaiveDate) -> bool {
    entry.entry_date <= today && entry.completed
}

/// Zählt alle Haken bis einschließlich today
pub fn count_completed(entries: &[Entry], today: NaiveDate) -> usize {
    let mut count = 0;

    for entry in entries {
        if is_counted(entry, today) {
            count += 1;
        }
    }
    count
}

/// Zählt alle Tagen mit mindestens einen abgeschlossenen Habit
pub fn count_active_days(entries: &[Entry], today: NaiveDate) -> usize {
    let mut days = HashSet::new();

    for entry in entries {
        if is_counted(entry, today) {
            days.insert(entry.entry_date);
        }
    }
    days.len()
}

/// Zählt wie oft ein Habit abgeschlossen wurde
fn count_checks_per_habit(entries: &[Entry], today: NaiveDate) -> HashMap<i64, usize> {
    let mut checks_per_habits = HashMap::new();

    for entry in entries {
        if is_counted(entry, today) {
            *checks_per_habits.entry(entry.habit_id).or_insert(0) += 1;
        }
    }
    checks_per_habits
}

/// Gibt ID des Habits mit den meisten haken zurück
/// Bei Gleichstand gewinnt die kleinere ID
/// Bei keinen Haken kommt None zurück
pub fn favourite_habit(entries: &[Entry], today: NaiveDate) -> Option<i64> {
    let checks_per_habits = count_checks_per_habit(entries, today);
    let mut favourite = None;
    let mut most_checks = 0;

    for (id, count) in checks_per_habits {
        if count > most_checks || (count == most_checks && Some(id) < favourite) {
            most_checks = count;
            favourite = Some(id);
        }
    }
    favourite
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(day: u32, completed: bool) -> Entry {
        Entry {
            habit_id: 1,
            entry_date: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            completed,
        }
    }

    fn entry_for(habit_id: i64, day: u32, completed: bool) -> Entry {
        Entry {
            habit_id,
            entry_date: NaiveDate::from_ymd_opt(2026, 12, day).unwrap(),
            completed,
        }
    }

    #[test]
    fn test_count_completed() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        let entries = vec![
            entry(27, true),
            entry(28, true),
            entry(26, false),
            entry(30, true),
        ];

        assert_eq!(count_completed(&entries, today), 2);
    }

    #[test]
    fn test_count_completed_zero() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let entries = vec![entry(27, true), entry(25, false)];

        assert_eq!(count_completed(&entries, today), 0);
    }

    #[test]
    fn test_count_completed_empty() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();

        assert_eq!(count_completed(&[], today), 0);
    }

    #[test]
    fn test_count_active_days() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        let entries = vec![
            entry(27, true),
            entry(28, true),
            entry(28, true),
            entry(26, false),
            entry(30, true),
            entry(30, true),
        ];

        assert_eq!(count_active_days(&entries, today), 2);
    }

    #[test]
    fn test_favourite_habit() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        let entries = vec![
            entry_for(2, 26, true),
            entry_for(2, 27, true),
            entry_for(1, 27, true),
            entry_for(1, 29, true),
            entry_for(1, 30, true),
        ];

        assert_eq!(favourite_habit(&entries, today), Some(2));
    }

    #[test]
    fn test_favourite_habit_empty() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();

        assert_eq!(favourite_habit(&[], today), None);
    }

    #[test]
    fn test_favourite_habit_tie() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
        let entries = vec![
            entry_for(2, 26, true),
            entry_for(2, 27, true),
            entry_for(1, 26, true),
            entry_for(1, 27, true),
        ];

        assert_eq!(favourite_habit(&entries, today), Some(1));
    }
}
