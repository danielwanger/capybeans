fn beans_required_for_level(level: i32) -> i32 {
    let mut total_beans = 0;

    for current_level in 1..level {
        total_beans += 100 + (current_level - 1) * 50;
    }
    total_beans
}

fn calculate_level(beans: i32) -> i32 {
    let mut level = 1;
    let mut next_level_beans = 100;

    while beans >= next_level_beans {
        level += 1;
        next_level_beans = beans_required_for_level(level);
    }
    level
}

fn beans_for_completed_habit()