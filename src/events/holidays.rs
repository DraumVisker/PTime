use crate::{Calendar, Date, convert};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Holiday {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub name_en: &'static str,
    pub name_fa: &'static str,
    pub source: &'static str,
}

const SOURCE: &str = "https://taghvimshamsi.ir/calendar/1405/";

pub static HOLIDAYS: &[Holiday] = &[
    Holiday {
        year: 1405,
        month: 1,
        day: 1,
        name_en: "Nowruz",
        name_fa: "نوروز",
        source: SOURCE,
    },
    Holiday {
        year: 1405,
        month: 1,
        day: 2,
        name_en: "Nowruz Holiday",
        name_fa: "تعطیلات نوروز",
        source: SOURCE,
    },
    Holiday {
        year: 1405,
        month: 1,
        day: 3,
        name_en: "Nowruz Holiday",
        name_fa: "تعطیلات نوروز",
        source: SOURCE,
    },
    Holiday {
        year: 1405,
        month: 1,
        day: 4,
        name_en: "Nowruz Holiday",
        name_fa: "تعطیلات نوروز",
        source: SOURCE,
    },
    Holiday {
        year: 1405,
        month: 1,
        day: 12,
        name_en: "Islamic Republic Day",
        name_fa: "روز جمهوری اسلامی",
        source: SOURCE,
    },
    Holiday {
        year: 1405,
        month: 1,
        day: 13,
        name_en: "Nature Day",
        name_fa: "روز طبیعت",
        source: SOURCE,
    },
];

pub fn holidays_on(date: &Date, calendar: Calendar) -> Vec<&'static Holiday> {
    let Some(solar) = convert(date, calendar, Calendar::SolarHijri) else {
        return Vec::new();
    };

    HOLIDAYS
        .iter()
        .filter(|holiday| {
            holiday.year == solar.year && holiday.month == solar.month && holiday.day == solar.day
        })
        .collect()
}
