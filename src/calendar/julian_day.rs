use crate::calendar::date::Date;
use crate::calendar::{gregorian, solar_hijri};

pub type JulianDay = i64;

const BREAK_YEARS: [i32; 20] = [
    -61, 9, 38, 199, 426, 686, 756, 818, 1111, 1181, 1210, 1635, 2060, 2097, 2192, 2262, 2324,
    2394, 2456, 3178,
];

pub fn gregorian_to_jdn(date: &Date) -> Option<JulianDay> {
    if !gregorian::is_valid_date(date) {
        return None;
    }

    let year = i64::from(date.year);
    let month = i64::from(date.month);
    let day = i64::from(date.day);

    let a = (14 - month) / 12;
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;

    Some(
        day + (153 * m + 2) / 5 + 365 * y + y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400)
            - 32045,
    )
}

pub fn jdn_to_gregorian(jdn: JulianDay) -> Option<Date> {
    let first = gregorian_to_jdn(&Date {
        year: i32::MIN,
        month: 1,
        day: 1,
    })?;

    let last = gregorian_to_jdn(&Date {
        year: i32::MAX,
        month: 12,
        day: 31,
    })?;

    if !(first..=last).contains(&jdn) {
        return None;
    }

    let mut low = i64::from(i32::MIN);
    let mut high = i64::from(i32::MAX);

    while low < high {
        let middle = low + (high - low + 1) / 2;

        let start = gregorian_to_jdn(&Date {
            year: i32::try_from(middle).ok()?,
            month: 1,
            day: 1,
        })?;

        if start <= jdn {
            low = middle;
        } else {
            high = middle - 1;
        }
    }

    let year = i32::try_from(low).ok()?;

    let start = gregorian_to_jdn(&Date {
        year,
        month: 1,
        day: 1,
    })?;

    let mut remaining = jdn - start;

    for month in 1..=12 {
        let length = i64::from(gregorian::days_in_month(year, month)?);

        if remaining < length {
            return Some(Date {
                year,
                month,
                day: u8::try_from(remaining + 1).ok()?,
            });
        }

        remaining -= length;
    }

    None
}

pub fn solar_year_start_jdn(year: i32) -> Option<JulianDay> {
    if !solar_hijri::is_supported_year(year) {
        return None;
    }

    let gregorian_year = year.checked_add(621)?;

    let mut leap_j = -14;
    let mut previous = BREAK_YEARS[0];
    let mut jump = 0;

    for current in BREAK_YEARS.iter().copied().skip(1) {
        jump = current - previous;

        if year < current {
            break;
        }

        leap_j += (jump / 33) * 8 + (jump % 33) / 4;

        previous = current;
    }

    let n = year - previous;

    leap_j += (n / 33) * 8 + ((n % 33) + 3) / 4;

    if jump % 33 == 4 && jump - n == 4 {
        leap_j += 1;
    }

    let leap_g = gregorian_year / 4 - ((gregorian_year / 100 + 1) * 3) / 4 - 150;

    let march = 20 + leap_j - leap_g;

    gregorian_to_jdn(&Date {
        year: gregorian_year,
        month: 3,
        day: u8::try_from(march).ok()?,
    })
}

pub fn solar_hijri_to_jdn(date: &Date) -> Option<JulianDay> {
    let ordinal = solar_hijri::day_of_year(date)?;
    let start = solar_year_start_jdn(date.year)?;

    start.checked_add(i64::from(ordinal) - 1)
}

pub fn jdn_to_solar_hijri(jdn: JulianDay) -> Option<Date> {
    let first = solar_year_start_jdn(solar_hijri::MIN_YEAR)?;

    let last_year = solar_hijri::MAX_YEAR;

    let last =
        solar_year_start_jdn(last_year)? + i64::from(solar_hijri::days_in_year(last_year)?) - 1;

    if !(first..=last).contains(&jdn) {
        return None;
    }

    let mut low = solar_hijri::MIN_YEAR;
    let mut high = solar_hijri::MAX_YEAR;

    while low < high {
        let middle = low + (high - low + 1) / 2;
        let start = solar_year_start_jdn(middle)?;

        if start <= jdn {
            low = middle;
        } else {
            high = middle - 1;
        }
    }

    let year = low;
    let start = solar_year_start_jdn(year)?;

    let mut remaining = jdn - start;

    for month in 1..=12 {
        let length = i64::from(solar_hijri::days_in_month(year, month)?);

        if remaining < length {
            return Some(Date {
                year,
                month,
                day: u8::try_from(remaining + 1).ok()?,
            });
        }

        remaining -= length;
    }

    None
}
