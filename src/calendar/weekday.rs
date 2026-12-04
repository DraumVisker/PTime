use crate::calendar::converter::{Calendar, to_jdn};
use crate::calendar::date::Date;
use crate::calendar::julian_day::JulianDay;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weekday {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

impl Weekday {
    pub fn from_jdn(jdn: JulianDay) -> Self {
        match jdn.rem_euclid(7) {
            0 => Self::Monday,
            1 => Self::Tuesday,
            2 => Self::Wednesday,
            3 => Self::Thursday,
            4 => Self::Friday,
            5 => Self::Saturday,
            _ => Self::Sunday,
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            Self::Monday => "Monday",
            Self::Tuesday => "Tuesday",
            Self::Wednesday => "Wednesday",
            Self::Thursday => "Thursday",
            Self::Friday => "Friday",
            Self::Saturday => "Saturday",
            Self::Sunday => "Sunday",
        }
    }

    pub fn name_fa(self) -> &'static str {
        match self {
            Self::Monday => "دوشنبه",
            Self::Tuesday => "سه‌شنبه",
            Self::Wednesday => "چهارشنبه",
            Self::Thursday => "پنجشنبه",
            Self::Friday => "جمعه",
            Self::Saturday => "شنبه",
            Self::Sunday => "یکشنبه",
        }
    }

    pub fn iso_number(self) -> u8 {
        match self {
            Self::Monday => 1,
            Self::Tuesday => 2,
            Self::Wednesday => 3,
            Self::Thursday => 4,
            Self::Friday => 5,
            Self::Saturday => 6,
            Self::Sunday => 7,
        }
    }

    pub fn iranian_number(self) -> u8 {
        match self {
            Self::Saturday => 1,
            Self::Sunday => 2,
            Self::Monday => 3,
            Self::Tuesday => 4,
            Self::Wednesday => 5,
            Self::Thursday => 6,
            Self::Friday => 7,
        }
    }
}

pub fn day_of_week(date: &Date, calendar: Calendar) -> Option<Weekday> {
    let jdn = to_jdn(date, calendar)?;

    Some(Weekday::from_jdn(jdn))
}
