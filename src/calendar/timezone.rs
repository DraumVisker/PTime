use chrono::{DateTime, Datelike, Offset, Timelike, Utc};

use chrono_tz::{Asia::Tehran, Tz};

use super::calculations::system_unix_timestamp;
use super::converter::{Calendar, convert};
use super::date::Date;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub offset_seconds: i32,
}

impl ClockTime {
    pub fn format(&self) -> String {
        format!("{:02}:{:02}:{:02}", self.hour, self.minute, self.second,)
    }

    pub fn offset_string(&self) -> String {
        let offset = self.offset_seconds.unsigned_abs();

        let sign = if self.offset_seconds < 0 { '-' } else { '+' };

        let hours = offset / 3600;
        let minutes = (offset % 3600) / 60;
        let seconds = offset % 60;

        if seconds == 0 {
            format!("UTC{sign}{hours:02}:{minutes:02}")
        } else {
            format!("UTC{sign}{hours:02}:{minutes:02}:{seconds:02}")
        }
    }
}

pub fn timezone_name(calendar: Calendar) -> &'static str {
    match calendar {
        Calendar::Gregorian => "UTC",
        Calendar::SolarHijri | Calendar::Imperial => "Asia/Tehran",
    }
}

fn timezone(calendar: Calendar) -> Tz {
    match calendar {
        Calendar::Gregorian => chrono_tz::UTC,
        Calendar::SolarHijri | Calendar::Imperial => Tehran,
    }
}

fn datetime_at(timestamp: i64, calendar: Calendar) -> Option<DateTime<Tz>> {
    let utc = DateTime::<Utc>::from_timestamp(timestamp, 0)?;

    let zoned = utc.with_timezone(&timezone(calendar));

    utc.naive_utc()
        .checked_add_signed(chrono::TimeDelta::seconds(i64::from(
            zoned.offset().fix().local_minus_utc(),
        )))?;

    Some(zoned)
}

pub fn date_at(timestamp: i64, calendar: Calendar) -> Option<Date> {
    let datetime = datetime_at(timestamp, calendar)?;

    let gregorian = Date {
        year: datetime.year(),
        month: u8::try_from(datetime.month()).ok()?,
        day: u8::try_from(datetime.day()).ok()?,
    };

    convert(&gregorian, Calendar::Gregorian, calendar)
}

pub fn clock_at(timestamp: i64, calendar: Calendar) -> Option<ClockTime> {
    let datetime = datetime_at(timestamp, calendar)?;

    Some(ClockTime {
        hour: u8::try_from(datetime.hour()).ok()?,
        minute: u8::try_from(datetime.minute()).ok()?,
        second: u8::try_from(datetime.second()).ok()?,
        offset_seconds: datetime.offset().fix().local_minus_utc(),
    })
}

pub fn today(calendar: Calendar) -> Option<Date> {
    date_at(system_unix_timestamp()?, calendar)
}

pub struct TodaySnapshot {
    pub timestamp: i64,

    pub gregorian: Date,
    pub solar_hijri: Date,
    pub imperial: Date,

    pub utc_clock: ClockTime,
    pub tehran_clock: ClockTime,
}

impl TodaySnapshot {
    pub fn at(timestamp: i64) -> Option<Self> {
        let gregorian = date_at(timestamp, Calendar::Gregorian)?;

        let solar_hijri = date_at(timestamp, Calendar::SolarHijri)?;

        let imperial = convert(&solar_hijri, Calendar::SolarHijri, Calendar::Imperial)?;

        Some(Self {
            timestamp,
            gregorian,
            solar_hijri,
            imperial,

            utc_clock: clock_at(timestamp, Calendar::Gregorian)?,

            tehran_clock: clock_at(timestamp, Calendar::SolarHijri)?,
        })
    }

    pub fn now() -> Option<Self> {
        Self::at(system_unix_timestamp()?)
    }

    pub fn date(&self, calendar: Calendar) -> &Date {
        match calendar {
            Calendar::Gregorian => &self.gregorian,
            Calendar::SolarHijri => &self.solar_hijri,
            Calendar::Imperial => &self.imperial,
        }
    }

    pub fn clock(&self, calendar: Calendar) -> &ClockTime {
        match calendar {
            Calendar::Gregorian => &self.utc_clock,
            Calendar::SolarHijri | Calendar::Imperial => &self.tehran_clock,
        }
    }
}

impl TodaySnapshot {
    pub fn year_progress(&self, calendar: Calendar) -> Option<super::progress::YearProgress> {
        super::progress::YearProgress::calculate(self.date(calendar), calendar)
    }
}
