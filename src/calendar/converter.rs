use crate::calendar::date::Date;
use crate::calendar::julian_day::JulianDay;
use crate::calendar::{imperial, julian_day};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Calendar {
    Gregorian,
    SolarHijri,
    Imperial,
}

pub fn to_jdn(date: &Date, calendar: Calendar) -> Option<JulianDay> {
    match calendar {
        Calendar::Gregorian => julian_day::gregorian_to_jdn(date),

        Calendar::SolarHijri => julian_day::solar_hijri_to_jdn(date),

        Calendar::Imperial => {
            let solar_date = imperial::to_solar_hijri(date)?;

            julian_day::solar_hijri_to_jdn(&solar_date)
        }
    }
}

pub fn from_jdn(jdn: JulianDay, calendar: Calendar) -> Option<Date> {
    match calendar {
        Calendar::Gregorian => julian_day::jdn_to_gregorian(jdn),

        Calendar::SolarHijri => julian_day::jdn_to_solar_hijri(jdn),

        Calendar::Imperial => {
            let solar_date = julian_day::jdn_to_solar_hijri(jdn)?;

            imperial::from_solar_hijri(&solar_date)
        }
    }
}

pub fn convert(date: &Date, source: Calendar, target: Calendar) -> Option<Date> {
    let jdn = to_jdn(date, source)?;

    from_jdn(jdn, target)
}

pub fn gregorian_to_solar_hijri(date: &Date) -> Option<Date> {
    convert(date, Calendar::Gregorian, Calendar::SolarHijri)
}

pub fn solar_hijri_to_gregorian(date: &Date) -> Option<Date> {
    convert(date, Calendar::SolarHijri, Calendar::Gregorian)
}

pub fn gregorian_to_imperial(date: &Date) -> Option<Date> {
    convert(date, Calendar::Gregorian, Calendar::Imperial)
}

pub fn imperial_to_gregorian(date: &Date) -> Option<Date> {
    convert(date, Calendar::Imperial, Calendar::Gregorian)
}

pub fn solar_hijri_to_imperial(date: &Date) -> Option<Date> {
    convert(date, Calendar::SolarHijri, Calendar::Imperial)
}

pub fn imperial_to_solar_hijri(date: &Date) -> Option<Date> {
    convert(date, Calendar::Imperial, Calendar::SolarHijri)
}
