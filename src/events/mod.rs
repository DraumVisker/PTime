mod catalog;

use crate::calendar::calculations::is_valid_date;
use crate::{Calendar, Date, convert};

pub use catalog::EVENTS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventCategory {
    Official,
    Cultural,
    Historical,
    Religious,
    International,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventRule {
    Annual {
        calendar: Calendar,
        month: u8,
        day: u8,
    },
    Fixed {
        calendar: Calendar,
        year: i32,
        month: u8,
        day: u8,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct Event {
    pub id: &'static str,
    pub name_en: &'static str,
    pub name_fa: &'static str,
    pub description_en: &'static str,
    pub description_fa: &'static str,
    pub category: EventCategory,
    pub rule: EventRule,
    pub valid_from: Option<i32>,
    pub valid_until: Option<i32>,
    pub source: &'static str,
}

impl Event {
    pub fn matches(&self, date: &Date, calendar: Calendar) -> bool {
        let target = match self.rule {
            EventRule::Annual { calendar, .. } | EventRule::Fixed { calendar, .. } => calendar,
        };

        let Some(date) = convert(date, calendar, target) else {
            return false;
        };

        if self.valid_from.is_some_and(|year| date.year < year)
            || self.valid_until.is_some_and(|year| date.year > year)
        {
            return false;
        }

        match self.rule {
            EventRule::Annual { month, day, .. } => date.month == month && date.day == day,

            EventRule::Fixed {
                year, month, day, ..
            } => date.year == year && date.month == month && date.day == day,
        }
    }
}

pub fn events_on(date: &Date, calendar: Calendar) -> Vec<&'static Event> {
    if !is_valid_date(date, calendar) {
        return Vec::new();
    }

    EVENTS
        .iter()
        .filter(|event| event.matches(date, calendar))
        .collect()
}

pub fn events_by_category(category: EventCategory) -> Vec<&'static Event> {
    EVENTS
        .iter()
        .filter(|event| event.category == category)
        .collect()
}

pub fn event_by_id(id: &str) -> Option<&'static Event> {
    EVENTS.iter().find(|event| event.id == id)
}

pub fn all_events() -> &'static [Event] {
    EVENTS
}

pub mod holidays;

pub mod upcoming;

pub use upcoming::{DailyEvents, upcoming_events, upcoming_today};

pub use holidays::{Holiday, holidays_on};

pub mod search;
pub use search::search_events;
