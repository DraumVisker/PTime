use super::calculations::{day_of_year, days_in_year, days_remaining_in_year, is_leap_year};

use super::converter::Calendar;
use super::date::Date;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YearProgress {
    pub year: i32,
    pub elapsed: u16,
    pub total: u16,
    pub remaining: u16,
    pub percentage: f64,
    pub leap_year: bool,
}

impl YearProgress {
    pub fn calculate(date: &Date, calendar: Calendar) -> Option<Self> {
        let elapsed = day_of_year(date, calendar)?;
        let total = days_in_year(date.year, calendar)?;

        let remaining = days_remaining_in_year(date, calendar)?;

        let percentage = f64::from(elapsed) * 100.0 / f64::from(total);

        Some(Self {
            year: date.year,
            elapsed,
            total,
            remaining,
            percentage,
            leap_year: is_leap_year(date.year, calendar)?,
        })
    }

    pub fn filled_cells(&self, width: usize) -> usize {
        (self.percentage / 100.0 * width as f64).floor() as usize
    }
}
