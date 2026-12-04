use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::calendar::converter::Calendar;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub calendar: Calendar,
    pub language: Option<crate::renderer::language::Language>,
    pub numerals: Option<crate::renderer::language::Numerals>,
    pub week_start: Option<crate::renderer::language::WeekStart>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            calendar: Calendar::SolarHijri,
            language: None,
            numerals: None,
            week_start: None,
        }
    }
}

pub fn calendar_name(calendar: Calendar) -> &'static str {
    match calendar {
        Calendar::Gregorian => "gregorian",
        Calendar::SolarHijri => "solar",
        Calendar::Imperial => "imperial",
    }
}

pub fn parse_calendar(value: &str) -> Option<Calendar> {
    match value.trim().to_ascii_lowercase().as_str() {
        "gregorian" | "miladi" | "g" => Some(Calendar::Gregorian),
        "solar" | "shamsi" | "jalali" | "s" => Some(Calendar::SolarHijri),
        "imperial" | "shahanshahi" | "i" => Some(Calendar::Imperial),
        _ => None,
    }
}

pub fn config_path() -> io::Result<PathBuf> {
    if let Some(value) = env::var_os("XDG_CONFIG_HOME") {
        let path = PathBuf::from(value);

        if path.is_absolute() {
            return Ok(path.join("ptime").join("config.toml"));
        }
    }

    let home = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "HOME directory is unavailable"))?;

    Ok(home.join(".config").join("ptime").join("config.toml"))
}

impl Config {
    pub fn serialize(&self) -> String {
        use crate::renderer::language::{Language, Numerals, WeekStart};
        let mut result = format!("calendar = \"{}\"\n", calendar_name(self.calendar));
        for (key, value) in [
            (
                "language",
                self.language.map(|v| match v {
                    Language::English => "en",
                    Language::Persian => "fa",
                }),
            ),
            (
                "digits",
                self.numerals.map(|v| match v {
                    Numerals::Latin => "latin",
                    Numerals::Persian => "persian",
                }),
            ),
            (
                "week-start",
                self.week_start.map(|v| match v {
                    WeekStart::Monday => "monday",
                    WeekStart::Saturday => "saturday",
                    WeekStart::Sunday => "sunday",
                }),
            ),
        ] {
            if let Some(value) = value {
                result.push_str(&format!("{key} = \"{value}\"\n"));
            }
        }
        result
    }

    pub fn set(&mut self, key: &str, value: &str) -> io::Result<()> {
        use crate::renderer::language::{Language, Numerals, WeekStart};
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Unsupported configuration key or value",
            )
        };
        match key {
            "calendar" => self.calendar = parse_calendar(value).ok_or_else(invalid)?,
            "language" => {
                self.language = match value {
                    "en" => Some(Language::English),
                    "fa" => Some(Language::Persian),
                    "auto" => None,
                    _ => return Err(invalid()),
                }
            }
            "digits" => {
                self.numerals = match value {
                    "latin" => Some(Numerals::Latin),
                    "persian" => Some(Numerals::Persian),
                    "auto" => None,
                    _ => return Err(invalid()),
                }
            }
            "week-start" => {
                self.week_start = match value {
                    "monday" => Some(WeekStart::Monday),
                    "saturday" => Some(WeekStart::Saturday),
                    "sunday" => Some(WeekStart::Sunday),
                    "auto" => None,
                    _ => return Err(invalid()),
                }
            }
            _ => return Err(invalid()),
        }
        Ok(())
    }

    pub fn parse(content: &str) -> io::Result<Self> {
        let mut config = Self::default();
        let mut seen = std::collections::BTreeSet::new();
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let invalid =
                || io::Error::new(io::ErrorKind::InvalidData, "Invalid configuration entry");
            let (key, value) = line.split_once('=').ok_or_else(invalid)?;
            let key = key.trim();
            if !seen.insert(key) {
                return Err(invalid());
            }
            let value = value
                .trim()
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .ok_or_else(invalid)?;
            config.set(key, value)?;
        }
        Ok(config)
    }

    pub fn load_from(path: &Path) -> io::Result<Self> {
        match fs::read_to_string(path) {
            Ok(content) => Self::parse(&content),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        let parent = path.parent().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "Invalid configuration path")
        })?;

        fs::create_dir_all(parent)?;

        let temporary = parent.join(format!(".config.toml.{}.tmp", std::process::id()));

        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;

        let result = (|| {
            file.write_all(self.serialize().as_bytes())?;
            file.sync_all()?;
            drop(file);

            fs::rename(&temporary, path)?;

            Ok(())
        })();

        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }

        result
    }

    pub fn load() -> io::Result<Self> {
        Self::load_from(&config_path()?)
    }

    pub fn save(&self) -> io::Result<()> {
        self.save_to(&config_path()?)
    }
}

#[cfg(test)]
mod tests;
