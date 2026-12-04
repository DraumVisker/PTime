use crate::calendar::calculations::{add_days, is_valid_date};
use crate::{Calendar, Date};

use super::holidays::{Holiday, holidays_on};
use super::{Event, events_on};

#[derive(Debug)]
pub struct DailyEvents {
    pub date: Date,
    pub calendar: Calendar,
    pub days_until: u32,
    pub events: Vec<&'static Event>,
    pub holidays: Vec<&'static Holiday>,
}

pub fn upcoming_events(start: &Date, calendar: Calendar, days: u32) -> Option<Vec<DailyEvents>> {
    if !is_valid_date(start, calendar) || days > 3660 {
        return None;
    }

    let mut result = Vec::new();

    for offset in 0..=days {
        let date = add_days(start, i64::from(offset), calendar)?;

        let events = events_on(&date, calendar);
        let holidays = holidays_on(&date, calendar);

        if events.is_empty() && holidays.is_empty() {
            continue;
        }

        result.push(DailyEvents {
            date,
            calendar,
            days_until: offset,
            events,
            holidays,
        });
    }

    Some(result)
}

pub fn upcoming_today(calendar: Calendar, days: u32) -> Option<Vec<DailyEvents>> {
    let today = crate::today(calendar)?;

    upcoming_events(&today, calendar, days)
}
