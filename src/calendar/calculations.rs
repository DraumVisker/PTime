use std::cmp::Ordering;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::calendar::{gregorian, imperial, solar_hijri};

use crate::calendar::converter::{Calendar, convert, from_jdn, to_jdn};

use crate::calendar::date::Date;

const UNIX_EPOCH_JDN: i64 = 2440588;
const SECONDS_PER_DAY: i64 = 86400;

pub fn is_valid_date(date: &Date, calendar: Calendar) -> bool {
    match calendar {
        Calendar::Gregorian => gregorian::is_valid_date(date),
        Calendar::SolarHijri => solar_hijri::is_valid_date(date),
        Calendar::Imperial => imperial::is_valid_date(date),
    }
}

pub fn is_leap_year(year: i32, calendar: Calendar) -> Option<bool> {
    match calendar {
        Calendar::Gregorian => Some(gregorian::is_leap_year(year)),
        Calendar::SolarHijri => solar_hijri::is_leap_year(year),
        Calendar::Imperial => imperial::is_leap_year(year),
    }
}

pub fn days_in_month(year: i32, month: u8, calendar: Calendar) -> Option<u8> {
    match calendar {
        Calendar::Gregorian => gregorian::days_in_month(year, month),
        Calendar::SolarHijri => solar_hijri::days_in_month(year, month),
        Calendar::Imperial => imperial::days_in_month(year, month),
    }
}

pub fn days_in_year(year: i32, calendar: Calendar) -> Option<u16> {
    if is_leap_year(year, calendar)? {
        Some(366)
    } else {
        Some(365)
    }
}

pub fn day_of_year(date: &Date, calendar: Calendar) -> Option<u16> {
    match calendar {
        Calendar::Gregorian => gregorian::day_of_year(date),
        Calendar::SolarHijri => solar_hijri::day_of_year(date),
        Calendar::Imperial => imperial::day_of_year(date),
    }
}

pub fn add_days(date: &Date, days: i64, calendar: Calendar) -> Option<Date> {
    let jdn = to_jdn(date, calendar)?;
    let result = jdn.checked_add(days)?;

    from_jdn(result, calendar)
}

pub fn subtract_days(date: &Date, days: i64, calendar: Calendar) -> Option<Date> {
    let jdn = to_jdn(date, calendar)?;
    let result = jdn.checked_sub(days)?;

    from_jdn(result, calendar)
}

pub fn add_weeks(date: &Date, weeks: i64, calendar: Calendar) -> Option<Date> {
    add_days(date, weeks.checked_mul(7)?, calendar)
}

pub fn subtract_weeks(date: &Date, weeks: i64, calendar: Calendar) -> Option<Date> {
    subtract_days(date, weeks.checked_mul(7)?, calendar)
}

pub fn add_months(date: &Date, months: i64, calendar: Calendar) -> Option<Date> {
    if !is_valid_date(date, calendar) {
        return None;
    }

    let current_month = i64::from(date.year) * 12 + i64::from(date.month) - 1;

    let target_month = current_month.checked_add(months)?;

    let year = i32::try_from(target_month.div_euclid(12)).ok()?;

    let month = u8::try_from(target_month.rem_euclid(12) + 1).ok()?;

    let max_days = days_in_month(year, month, calendar)?;

    Some(Date {
        year,
        month,
        day: date.day.min(max_days),
    })
}

pub fn subtract_months(date: &Date, months: i64, calendar: Calendar) -> Option<Date> {
    add_months(date, months.checked_neg()?, calendar)
}

pub fn add_years(date: &Date, years: i64, calendar: Calendar) -> Option<Date> {
    if !is_valid_date(date, calendar) {
        return None;
    }

    let target_year = i64::from(date.year).checked_add(years)?;

    let year = i32::try_from(target_year).ok()?;

    let max_days = days_in_month(year, date.month, calendar)?;

    Some(Date {
        year,
        month: date.month,
        day: date.day.min(max_days),
    })
}

pub fn subtract_years(date: &Date, years: i64, calendar: Calendar) -> Option<Date> {
    add_years(date, years.checked_neg()?, calendar)
}

pub fn days_between(
    first: &Date,
    first_calendar: Calendar,
    second: &Date,
    second_calendar: Calendar,
) -> Option<i64> {
    let first_jdn = to_jdn(first, first_calendar)?;
    let second_jdn = to_jdn(second, second_calendar)?;

    second_jdn.checked_sub(first_jdn)
}

pub fn compare_dates(
    first: &Date,
    first_calendar: Calendar,
    second: &Date,
    second_calendar: Calendar,
) -> Option<Ordering> {
    let first_jdn = to_jdn(first, first_calendar)?;
    let second_jdn = to_jdn(second, second_calendar)?;

    Some(first_jdn.cmp(&second_jdn))
}

pub fn days_remaining_in_year(date: &Date, calendar: Calendar) -> Option<u16> {
    let total = days_in_year(date.year, calendar)?;
    let ordinal = day_of_year(date, calendar)?;

    total.checked_sub(ordinal)
}

pub fn first_day_of_month(date: &Date, calendar: Calendar) -> Option<Date> {
    if !is_valid_date(date, calendar) {
        return None;
    }

    Some(Date {
        year: date.year,
        month: date.month,
        day: 1,
    })
}

pub fn last_day_of_month(date: &Date, calendar: Calendar) -> Option<Date> {
    if !is_valid_date(date, calendar) {
        return None;
    }

    Some(Date {
        year: date.year,
        month: date.month,
        day: days_in_month(date.year, date.month, calendar)?,
    })
}

pub fn first_day_of_year(date: &Date, calendar: Calendar) -> Option<Date> {
    if !is_valid_date(date, calendar) {
        return None;
    }

    Some(Date {
        year: date.year,
        month: 1,
        day: 1,
    })
}

pub fn last_day_of_year(date: &Date, calendar: Calendar) -> Option<Date> {
    if !is_valid_date(date, calendar) {
        return None;
    }

    Some(Date {
        year: date.year,
        month: 12,
        day: days_in_month(date.year, 12, calendar)?,
    })
}

pub fn unix_timestamp_to_date(timestamp: i64, calendar: Calendar) -> Option<Date> {
    let days = timestamp.div_euclid(SECONDS_PER_DAY);

    let jdn = UNIX_EPOCH_JDN.checked_add(days)?;

    from_jdn(jdn, calendar)
}

pub fn system_unix_timestamp() -> Option<i64> {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_secs()).ok(),
        Err(error) => {
            let duration = error.duration();

            let seconds = i64::try_from(duration.as_secs()).ok()?;

            let timestamp = seconds.checked_neg()?;

            if duration.subsec_nanos() > 0 {
                timestamp.checked_sub(1)
            } else {
                Some(timestamp)
            }
        }
    }
}

pub fn today_utc(calendar: Calendar) -> Option<Date> {
    unix_timestamp_to_date(system_unix_timestamp()?, calendar)
}

pub fn today_local(calendar: Calendar) -> Option<Date> {
    let output = Command::new("/usr/bin/date")
        .arg("+%Y %m %d")
        .env("LC_ALL", "C")
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = std::str::from_utf8(&output.stdout).ok()?;

    let mut parts = text.split_whitespace();

    let date = Date {
        year: parts.next()?.parse().ok()?,
        month: parts.next()?.parse().ok()?,
        day: parts.next()?.parse().ok()?,
    };

    if parts.next().is_some() {
        return None;
    }

    convert(&date, Calendar::Gregorian, calendar)
}
