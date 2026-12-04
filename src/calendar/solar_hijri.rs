use crate::calendar::date::Date;

pub const MIN_YEAR: i32 = -61;
pub const MAX_YEAR: i32 = 3177;

const BREAK_YEARS: [i32; 20] = [
    -61, 9, 38, 199, 426, 686, 756, 818, 1111, 1181, 1210, 1635, 2060, 2097, 2192, 2262, 2324,
    2394, 2456, 3178,
];

pub fn is_supported_year(year: i32) -> bool {
    (MIN_YEAR..=MAX_YEAR).contains(&year)
}

pub fn is_leap_year(year: i32) -> Option<bool> {
    if !is_supported_year(year) {
        return None;
    }

    for interval in BREAK_YEARS.windows(2) {
        let start = interval[0];
        let end = interval[1];

        if year >= start && year < end {
            let cycle_length = end - start;
            let mut offset = year - start;

            if cycle_length - offset < 6 {
                offset = offset - cycle_length + ((cycle_length + 4) / 33) * 33;
            }

            let leap_position = ((offset + 1) % 33 - 1) % 4;

            return Some(leap_position == 0);
        }
    }

    None
}

pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    if !is_supported_year(year) {
        return None;
    }

    match month {
        1..=6 => Some(31),
        7..=11 => Some(30),
        12 => {
            if is_leap_year(year)? {
                Some(30)
            } else {
                Some(29)
            }
        }
        _ => None,
    }
}

pub fn days_in_year(year: i32) -> Option<u16> {
    if is_leap_year(year)? {
        Some(366)
    } else {
        Some(365)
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
