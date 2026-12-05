use crate::calendar::converter::Calendar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Persian,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numerals {
    Latin,
    Persian,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekStart {
    Monday,
    Saturday,
    Sunday,
}

#[derive(Debug, Clone, Copy)]
pub struct RenderOptions {
    pub language: Language,
    pub numerals: Numerals,
    pub week_start: WeekStart,
    pub colors: bool,
    pub show_events: bool,
    pub show_progress: bool,
    pub show_clock: bool,
    pub compact: bool,
}

impl RenderOptions {
    pub fn for_calendar(calendar: Calendar) -> Self {
        Self {
            language: Language::English,
            numerals: Numerals::Latin,
            week_start: match calendar {
                Calendar::Gregorian => WeekStart::Monday,
                Calendar::SolarHijri | Calendar::Imperial => WeekStart::Saturday,
            },
            colors: true,
            show_events: true,
            show_progress: true,
            show_clock: true,
            compact: false,
        }
    }

    pub fn persian(mut self) -> Self {
        self.language = Language::Persian;
        self.numerals = Numerals::Persian;
        self
    }

    pub fn without_colors(mut self) -> Self {
        self.colors = false;
        self
    }
}
