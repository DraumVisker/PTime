use super::language::Language;
use crate::calendar::converter::Calendar;

const GREGORIAN_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const GREGORIAN_FA: [&str; 12] = [
    "ژانویه",
    "فوریه",
    "مارس",
    "آوریل",
    "مه",
    "ژوئن",
    "ژوئیه",
    "اوت",
    "سپتامبر",
    "اکتبر",
    "نوامبر",
    "دسامبر",
];

const IRANIAN_EN: [&str; 12] = [
    "Farvardin",
    "Ordibehesht",
    "Khordad",
    "Tir",
    "Mordad",
    "Shahrivar",
    "Mehr",
    "Aban",
    "Azar",
    "Dey",
    "Bahman",
    "Esfand",
];

const IRANIAN_FA: [&str; 12] = [
    "فروردین",
    "اردیبهشت",
    "خرداد",
    "تیر",
    "مرداد",
    "شهریور",
    "مهر",
    "آبان",
    "آذر",
    "دی",
    "بهمن",
    "اسفند",
];

pub fn month_name(month: u8, calendar: Calendar, language: Language) -> Option<&'static str> {
    let index = usize::from(month.checked_sub(1)?);

    let names = match (calendar, language) {
        (Calendar::Gregorian, Language::English) => &GREGORIAN_EN,
        (Calendar::Gregorian, Language::Persian) => &GREGORIAN_FA,
        (_, Language::English) => &IRANIAN_EN,
        (_, Language::Persian) => &IRANIAN_FA,
    };

    names.get(index).copied()
}

pub fn calendar_name(calendar: Calendar, language: Language) -> &'static str {
    match (calendar, language) {
        (Calendar::Gregorian, Language::English) => "Gregorian",
        (Calendar::Gregorian, Language::Persian) => "میلادی",
        (Calendar::SolarHijri, Language::English) => "Solar Hijri",
        (Calendar::SolarHijri, Language::Persian) => "هجری شمسی",
        (Calendar::Imperial, Language::English) => "Imperial Iranian",
        (Calendar::Imperial, Language::Persian) => "شاهنشاهی",
    }
}
