use std::collections::BTreeMap;

use ptime::config::parse_calendar;
use ptime::renderer::digits::to_latin_digits;
use ptime::{Calendar, Date};

#[derive(Debug, Default)]
pub struct Arguments {
    pub positional: Vec<String>,
    pub values: BTreeMap<String, String>,
    pub flags: Vec<String>,
}

impl Arguments {
    pub fn parse(args: Vec<String>) -> Result<Self, String> {
        let mut result = Self::default();
        let mut iter = args.into_iter();

        while let Some(argument) = iter.next() {
            let argument = match argument.as_str() {
                "-c" => "--calendar".to_owned(),
                "-h" => "--help".to_owned(),
                "-V" => "--version".to_owned(),
                _ => argument,
            };

            match argument.as_str() {
                "--theme" | "--format" | "--layout" | "--watch" | "--calendar" | "--lang"
                | "--digits" | "--week-start" | "--from" | "--to" | "--category" | "--days"
                | "--weeks" | "--months" | "--years" => {
                    let value = iter
                        .next()
                        .ok_or_else(|| format!("Missing value for {argument}"))?;

                    if value.starts_with("--") {
                        return Err(format!("Missing value for {argument}"));
                    }

                    if result.values.insert(argument.clone(), value).is_some() {
                        return Err(format!("Duplicate option: {argument}"));
                    }
                }

                "--json" | "--utc" | "--no-color" | "--once" | "--date-only" | "--time-only"
                | "--no-events" | "--no-progress" | "--no-clock" | "--help" | "--version" => {
                    if result.flags.contains(&argument) {
                        return Err(format!("Duplicate flag: {argument}"));
                    }

                    result.flags.push(argument);
                }

                _ if argument.starts_with("--") => {
                    return Err(format!("Unknown option: {argument}"));
                }

                _ => result.positional.push(argument),
            }
        }

        Ok(result)
    }

    pub fn value(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn flag(&self, key: &str) -> bool {
        self.flags.iter().any(|flag| flag == key)
    }

    pub fn require(&self, key: &str) -> Result<&str, String> {
        self.value(key)
            .ok_or_else(|| format!("Required option: {key}"))
    }

    pub fn validate_options(
        &self,
        allowed_values: &[&str],
        allowed_flags: &[&str],
    ) -> Result<(), String> {
        for key in self.values.keys() {
            if !allowed_values.contains(&key.as_str()) {
                return Err(format!("Option not supported for this command: {key}"));
            }
        }

        for key in &self.flags {
            if !allowed_flags.contains(&key.as_str()) {
                return Err(format!("Flag not supported for this command: {key}"));
            }
        }

        Ok(())
    }
}

pub fn calendar(value: &str) -> Result<Calendar, String> {
    parse_calendar(value).ok_or_else(|| format!("Unsupported calendar: {value}"))
}

pub fn number<T: std::str::FromStr>(value: &str) -> Result<T, String> {
    to_latin_digits(value)
        .parse()
        .map_err(|_| format!("Invalid number: {value}"))
}

pub fn parse_date(value: &str) -> Result<Date, String> {
    let normalized = to_latin_digits(value);

    let separator = if normalized.contains('/') { '/' } else { '-' };

    let mut parts = normalized.rsplitn(3, separator);

    let day = number::<u8>(parts.next().ok_or("Missing day")?)?;

    let month = number::<u8>(parts.next().ok_or("Missing month")?)?;

    let year = number::<i32>(parts.next().ok_or("Missing year")?)?;

    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err("Invalid date fields".to_owned());
    }

    Ok(Date { year, month, day })
}
