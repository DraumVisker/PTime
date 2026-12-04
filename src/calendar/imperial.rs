use crate::calendar::date::Date;
use crate::calendar::solar_hijri;

pub const YEAR_OFFSET: i32 = 1180;

pub const MIN_YEAR: i32 =
    solar_hijri::MIN_YEAR + YEAR_OFFSET;

pub const MAX_YEAR: i32 =
    solar_hijri::MAX_YEAR + YEAR_OFFSET;

pub fn is_supported_year(year: i32) -> bool {
    (MIN_YEAR..=MAX_YEAR).contains(&year)
}

pub fn to_solar_hijri_year(year: i32) -> Option<i32> {
    let solar_year = year.checked_sub(YEAR_OFFSET)?;

    if solar_hijri::is_supported_year(solar_year) {
        Some(solar_year)
    } else {
        None
    }
}

pub fn from_solar_hijri_year(year: i32) -> Option<i32> {
    if !solar_hijri::is_supported_year(year) {
        return None;
    }

    year.checked_add(YEAR_OFFSET)
}

pub fn to_solar_hijri(date: &Date) -> Option<Date> {
    let solar_date = Date {
        year: to_solar_hijri_year(date.year)?,
        month: date.month,
        day: date.day,
    };

    if solar_hijri::is_valid_date(&solar_date) {
        Some(solar_date)
    } else {
        None
    }
}

pub fn from_solar_hijri(date: &Date) -> Option<Date> {
    if !solar_hijri::is_valid_date(date) {
        return None;
    }

    Some(Date {
        year: from_solar_hijri_year(date.year)?,
        month: date.month,
        day: date.day,
    })
}

pub fn is_leap_year(year: i32) -> Option<bool> {
    let solar_year = to_solar_hijri_year(year)?;

    solar_hijri::is_leap_year(solar_year)
}

pub fn days_in_month(year: i32, month: u8) -> Option<u8> {
    let solar_year = to_solar_hijri_year(year)?;

    solar_hijri::days_in_month(solar_year, month)
}

pub fn days_in_year(year: i32) -> Option<u16> {
    let solar_year = to_solar_hijri_year(year)?;

    solar_hijri::days_in_year(solar_year)
}

pub fn is_valid_date(date: &Date) -> bool {
    to_solar_hijri(date).is_some()
}

pub fn day_of_year(date: &Date) -> Option<u16> {
    let solar_date = to_solar_hijri(date)?;

    solar_hijri::day_of_year(&solar_date)
}
