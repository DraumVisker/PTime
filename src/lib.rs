#![forbid(unsafe_code)]

//! Persian Time, History & Civilization.
//!
//! Calendar conversion, date arithmetic and rendering
//! for Gregorian, Solar Hijri and Imperial Iranian calendars.

pub mod calendar;
pub mod config;
pub mod renderer;

pub use calendar::date::Date;

pub use calendar::converter::{Calendar, convert, from_jdn, to_jdn};

pub use calendar::weekday::{Weekday, day_of_week};

pub use calendar::calculations::{
    add_days, add_months, add_weeks, add_years, compare_dates, days_between, subtract_days,
    subtract_months, subtract_weeks, subtract_years, today_local, today_utc,
};

pub use calendar::timezone::{TodaySnapshot, date_at, timezone_name, today};

pub use calendar::timezone::{ClockTime, clock_at};

pub use calendar::progress::YearProgress;

pub mod events;

pub use events::{
    DailyEvents, Event, EventCategory, EventRule, Holiday, events_on, holidays_on, upcoming_events,
    upcoming_today,
};

pub use events::search_events;

pub mod history;

pub mod astronomy;
