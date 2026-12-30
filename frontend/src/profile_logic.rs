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

pub fn calculate_level_progress(beans: i32) -> f64 {
    let beans = beans.max(0);
    let level = calculate_level(beans);
    let level_start = total_beans_required_for_level(level);
    let level_end = total_beans_required_for_level(level + 1);

    (beans - level_start) as f64 / (level_end - level_start) as f64
}

/*
pub fn beans_to_next_level(beans: i32) -> i32 {
    let level = calculate_level(beans);
    let level_end = total_beans_required_for_level(level + 1);

    level_end - beans.max(0)
}
*/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_total_beans_required_for_level() {
        assert_eq!(total_beans_required_for_level(1), 0);
        assert_eq!(total_beans_required_for_level(2), 100);
        assert_eq!(total_beans_required_for_level(3), 250);
        assert_eq!(total_beans_required_for_level(4), 450);
        assert_eq!(total_beans_required_for_level(5), 700);
    }

    #[test]
    fn test_calculate_level() {
        assert_eq!(calculate_level(0), 1);
        assert_eq!(calculate_level(99), 1);
        assert_eq!(calculate_level(100), 2);
        assert_eq!(calculate_level(249), 2);
        assert_eq!(calculate_level(250), 3);
        assert_eq!(calculate_level(450), 4);
        assert_eq!(calculate_level(700), 5);
        assert_eq!(calculate_level(-10), 1);
    }

    #[test]
    fn test_calculate_level_progress() {
        assert!((calculate_level_progress(0) - 0.0).abs() < 0.0001);
        assert!((calculate_level_progress(50) - 0.5).abs() < 0.0001);
        assert!((calculate_level_progress(100) - 0.0).abs() < 0.0001);
        assert!((calculate_level_progress(175) - 0.5).abs() < 0.0001);
        assert!((calculate_level_progress(250) - 0.0).abs() < 0.0001);
        assert!((calculate_level_progress(320) - 0.35).abs() < 0.0001);
        assert!((calculate_level_progress(-10) - 0.0).abs() < 0.0001);
    }

    /*
    #[test]
    fn test_beans_for_next_level() {
        assert_eq!(beans_to_next_level(320), 130);
        assert_eq!(beans_to_next_level(450), 250);
        assert_eq!(beans_to_next_level(0), 100);
    }
    */
}
