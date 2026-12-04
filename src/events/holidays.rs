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

const SOURCE: &str = "https://calendar.rooy.dad/en/1405";
const HISTORICAL_SOURCE: &str = "https://wikileaks.org/plusd/cables/1975TEHRAN11106_b.html";

// Selected civil holidays only, not a complete legal calendar.
pub static HOLIDAYS: &[Holiday] = &[
    Holiday {
        year: 1355,
        month: 8,
        day: 4,
        name_en: "Birthday of the Shahanshah (1976)",
        name_fa: "زادروز شاهنشاه (۱۳۵۵)",
        source: "https://wikileaks.org/plusd/cables/1976TEHRAN10247_b.html",
    },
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
        day: 13,
        name_en: "Nature Day",
        name_fa: "روز طبیعت",
        source: SOURCE,
    },
    Holiday {
        year: 1355,
        month: 1,
        day: 1,
        name_en: "Nowruz (1976)",
        name_fa: "نوروز ۱۳۵۵",
        source: HISTORICAL_SOURCE,
    },
    Holiday {
        year: 1355,
        month: 1,
        day: 2,
        name_en: "Nowruz holiday (1976)",
        name_fa: "تعطیلات نوروز ۱۳۵۵",
        source: HISTORICAL_SOURCE,
    },
    Holiday {
        year: 1355,
        month: 1,
        day: 13,
        name_en: "Sizdah Bedar (1976)",
        name_fa: "سیزده‌به‌در ۱۳۵۵",
        source: HISTORICAL_SOURCE,
    },
    Holiday {
        year: 1355,
        month: 5,
        day: 14,
        name_en: "Constitution Day (1976)",
        name_fa: "روز مشروطیت ۱۳۵۵",
        source: HISTORICAL_SOURCE,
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
