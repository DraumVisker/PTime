use crate::calendar::date::Date;

pub fn is_leap_year(year: i32) -> bool {
    if year % 400 == 0 {
        true
    } else if year % 100 == 0 {
        false
    } else {
        year % 4 == 0
    }
}

pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => {
            if is_leap_year(year) {
                Some(29)
            } else {
                Some(28)
            }
        }
        _ => None,
    }
}

pub fn is_valid_date(date: &Date) -> bool {
    match days_in_month(date.year, date.month) {
        Some(max_days) => date.day >= 1 && date.day <= max_days,
        None => false,
    }
}

pub fn day_of_year(date: &Date) -> Option<u16> {
    if !is_valid_date(date) {
        return None;
    }

    let mut total_days: u16 = 0;

    for month in 1..date.month {
        let days = days_in_month(date.year, month)?;
        total_days += u16::from(days);
    }

    total_days += u16::from(date.day);

    Some(total_days)
}
