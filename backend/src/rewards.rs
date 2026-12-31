use chrono::NaiveDate;

const BASE_BEANS: i32 = 100;
const BEANS_INCREMENT_PER_LEVEL: i32 = 50;

pub fn total_beans_required_for_level(level: i32) -> i32 {
    let mut total_beans = 0;

    for current_level in 1..level {
        total_beans += BASE_BEANS + (current_level - 1) * BEANS_INCREMENT_PER_LEVEL;
    }
    total_beans
}

pub fn calculate_level(beans: i32) -> i32 {
    let beans = beans.max(0);
    let mut level = 1;
    let mut next_level_beans = BASE_BEANS;

    while beans >= next_level_beans {
        level += 1;
        next_level_beans = total_beans_required_for_level(level + 1);
    }
    level
}

pub fn beans_for_completed_habit() -> i32 {
    3
}

pub fn add_beans(current_beans: i32, bean_change: i32) -> i32 {
    (current_beans.max(0) + bean_change).max(0)
}

#[allow(dead_code)] // nur provisorisch, weil sonst lässt mich clippy nicht committen
pub fn calculate_streak(days: &[NaiveDate], today: NaiveDate) -> i32 {
    let Some(&latest) = days.first() else {
        return 0; // wenn days leer ist
    };

    let no_streak_anymore = (today - latest).num_days() > 1;
    if no_streak_anymore {
        return 0;
    }

    let mut streak = 1;
    for pair in days.windows(2) {
        // Slice mit genau 2 Elementen
        if (pair[0] - pair[1]).num_days() == 1 {
            streak += 1;
        } else {
            break;
        }
    }
    streak
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_beans_required_for_level() {
        assert_eq!(total_beans_required_for_level(2), 100);
        assert_eq!(total_beans_required_for_level(3), 250);
        assert_eq!(total_beans_required_for_level(4), 450);
        assert_eq!(total_beans_required_for_level(5), 700);
        assert_eq!(total_beans_required_for_level(6), 1000);
        assert_eq!(total_beans_required_for_level(1), 0);
    }

    #[test]
    fn test_calculate_level() {
        assert_eq!(calculate_level(99), 1);
        assert_eq!(calculate_level(100), 2);
        assert_eq!(calculate_level(249), 2);
        assert_eq!(calculate_level(250), 3);
        assert_eq!(calculate_level(450), 4);
        assert_eq!(calculate_level(700), 5);
        assert_eq!(calculate_level(699), 4);
        assert_eq!(calculate_level(-10), 1);
        assert_eq!(calculate_level(0), 1);
    }

    #[test]
    fn test_beans_for_completed_habit() {
        assert_eq!(beans_for_completed_habit(), 3);
    }

    #[test]
    fn test_add_beans() {
        assert_eq!(add_beans(67, 3), 70);
        assert_eq!(add_beans(247, 3), 250);
        assert_eq!(add_beans(0, 3), 3);
        assert_eq!(add_beans(100, -3), 97);
        assert_eq!(add_beans(3, -3), 0);
        assert_eq!(add_beans(100, 0), 100);
        assert_eq!(add_beans(-10, 3), 3);
        assert_eq!(add_beans(-10, -3), 0);
    }

    #[test]
    fn test_calculate_streak() {
        let d = |day| NaiveDate::from_ymd_opt(2026, 12, day).unwrap();
        assert_eq!(calculate_streak(&[], d(29)), 0); // noch nichts
        assert_eq!(calculate_streak(&[d(29), d(28), d(27)], d(29)), 3); // Streak von 3 Tagen
        assert_eq!(calculate_streak(&[d(28), d(27)], d(29)), 2); // today hat keinen Haken
        assert_eq!(calculate_streak(&[d(27), d(26)], d(29)), 0); // Tag verpasst
        assert_eq!(calculate_streak(&[d(29), d(27)], d(29)), 1); // Lücke zwischen Tagen
    }
}
