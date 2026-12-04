use crate::Calendar;

use super::{Event, EventCategory, EventRule};

pub static EVENTS: &[Event] = &[
    Event {
        id: "nowruz",
        name_en: "Nowruz",
        name_fa: "نوروز",
        description_en: "Beginning of the Persian New Year.",
        description_fa: "آغاز سال نو ایرانی.",
        category: EventCategory::Cultural,
        rule: EventRule::Annual {
            calendar: Calendar::SolarHijri,
            month: 1,
            day: 1,
        },
        valid_from: None,
        valid_until: None,
        source: "https://iranippon.jp/calendar/?lang=en",
    },
    Event {
        id: "yalda",
        name_en: "Yalda Night",
        name_fa: "شب یلدا",
        description_en: "Traditional celebration on the last night of autumn.",
        description_fa: "جشن سنتی ایرانی در آخرین شب پاییز.",
        category: EventCategory::Cultural,
        rule: EventRule::Annual {
            calendar: Calendar::SolarHijri,
            month: 9,
            day: 30,
        },
        valid_from: None,
        valid_until: None,
        source: "https://ich.unesco.org/en/RL/yaldayelda-01877",
    },
];
