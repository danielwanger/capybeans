use std::array;

use sqlx::types::chrono;

fn next_month(year: i32, month: u32) -> Result<(i32, u32), String> {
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
