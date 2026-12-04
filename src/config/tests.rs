use super::*;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = loop {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);

            let path = env::temp_dir().join(format!("ptime-test-{}-{id}", std::process::id()));

            match fs::create_dir(&path) {
                Ok(()) => break path,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    continue;
                }
                Err(error) => panic!("{error}"),
            }
        };

        Self(path)
    }

    fn config_path(&self) -> PathBuf {
        self.0.join("config.toml")
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn test_factory_default() {
    assert_eq!(Config::default().calendar, Calendar::SolarHijri);
}

#[test]
fn test_parse_solar() {
    assert_eq!(parse_calendar("solar"), Some(Calendar::SolarHijri));
}

#[test]
fn test_parse_imperial() {
    assert_eq!(parse_calendar("imperial"), Some(Calendar::Imperial));
}

#[test]
fn test_parse_gregorian() {
    assert_eq!(parse_calendar("gregorian"), Some(Calendar::Gregorian));
}

#[test]
fn test_calendar_aliases() {
    assert_eq!(parse_calendar("SHAMSI"), Some(Calendar::SolarHijri));

    assert_eq!(parse_calendar("jalali"), Some(Calendar::SolarHijri));

    assert_eq!(parse_calendar("shahanshahi"), Some(Calendar::Imperial));

    assert_eq!(parse_calendar("miladi"), Some(Calendar::Gregorian));
}

#[test]
fn test_invalid_calendar() {
    assert_eq!(parse_calendar("unknown"), None);
    assert_eq!(parse_calendar(""), None);
    assert_eq!(parse_calendar("lunar"), None);
}

#[test]
fn test_default_serialization() {
    assert_eq!(Config::default().serialize(), "calendar = \"solar\"\n");
}

#[test]
fn test_configuration_parsing() {
    let config = Config::parse("calendar = \"imperial\"\n").unwrap();

    assert_eq!(config.calendar, Calendar::Imperial);
}

#[test]
fn test_comments_and_empty_lines() {
    let config = Config::parse("# PTime Configuration\n\ncalendar = \"solar\"\n").unwrap();

    assert_eq!(config.calendar, Calendar::SolarHijri);
}

#[test]
fn test_invalid_configuration() {
    for content in [
        "invalid",
        "calendar = \"unknown\"",
        "calendar =",
        "calendar = solar",
        "language = \"invalid\"",
        "calendar = \"solar\"\ncalendar = \"imperial\"",
    ] {
        assert!(Config::parse(content).is_err());
    }
}

#[test]
fn test_configuration_round_trip() {
    for calendar in [
        Calendar::Gregorian,
        Calendar::SolarHijri,
        Calendar::Imperial,
    ] {
        let config = Config {
            calendar,
            ..Config::default()
        };

        let restored = Config::parse(&config.serialize()).unwrap();

        assert_eq!(config, restored);
    }
}

#[test]
fn test_missing_configuration_file() {
    let directory = TestDirectory::new();
    let path = directory.config_path();

    let config = Config::load_from(&path).unwrap();

    assert_eq!(config, Config::default());
    assert!(!path.exists());
}

#[test]
fn test_save_and_load_configuration() {
    let directory = TestDirectory::new();
    let path = directory.config_path();

    let config = Config {
        calendar: Calendar::Imperial,
        ..Config::default()
    };

    config.save_to(&path).unwrap();

    let restored = Config::load_from(&path).unwrap();

    assert_eq!(restored, config);
}

#[test]
fn test_update_configuration() {
    let directory = TestDirectory::new();
    let path = directory.config_path();

    Config::default().save_to(&path).unwrap();

    let updated = Config {
        calendar: Calendar::Gregorian,
        ..Config::default()
    };

    updated.save_to(&path).unwrap();

    assert_eq!(Config::load_from(&path).unwrap(), updated);
}

#[test]
fn test_reset_configuration() {
    let directory = TestDirectory::new();
    let path = directory.config_path();

    Config {
        calendar: Calendar::Imperial,
        ..Config::default()
    }
    .save_to(&path)
    .unwrap();

    Config::default().save_to(&path).unwrap();

    assert_eq!(
        Config::load_from(&path).unwrap().calendar,
        Calendar::SolarHijri
    );
}

#[test]
fn preferences_round_trip() {
    let mut config = Config::default();
    config.set("language", "fa").unwrap();
    config.set("digits", "latin").unwrap();
    config.set("week-start", "sunday").unwrap();
    assert_eq!(Config::parse(&config.serialize()).unwrap(), config);
}
