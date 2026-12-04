use ptime::{Calendar, Date, TodaySnapshot, YearProgress, to_jdn};

const G: Calendar = Calendar::Gregorian;
const S: Calendar = Calendar::SolarHijri;
const I: Calendar = Calendar::Imperial;

fn progress(year: i32, month: u8, day: u8, calendar: Calendar) -> YearProgress {
    YearProgress::calculate(&Date { year, month, day }, calendar).unwrap()
}

fn sample_timestamp() -> i64 {
    let date = Date {
        year: 2026,
        month: 12,
        day: 4,
    };

    let jdn = to_jdn(&date, G).unwrap();

    (jdn - 2440588) * 86400 + 21 * 3600
}

#[test]
fn solar_progress() {
    let value = progress(1405, 9, 14, S);

    assert_eq!(value.elapsed, 260);
    assert_eq!(value.total, 365);
    assert_eq!(value.remaining, 105);
}

#[test]
fn imperial_progress() {
    let value = progress(2585, 9, 14, I);

    assert_eq!(value.elapsed, 260);
    assert_eq!(value.remaining, 105);
}

#[test]
fn gregorian_progress() {
    let value = progress(2026, 12, 4, G);

    assert_eq!(value.elapsed, 338);
    assert_eq!(value.remaining, 27);
}

#[test]
fn gregorian_leap_year() {
    let value = progress(2024, 2, 29, G);

    assert!(value.leap_year);
    assert_eq!(value.total, 366);
    assert_eq!(value.elapsed, 60);
    assert_eq!(value.remaining, 306);
}

#[test]
fn solar_leap_year() {
    let value = progress(1403, 12, 30, S);

    assert!(value.leap_year);
    assert_eq!(value.total, 366);
    assert_eq!(value.remaining, 0);
}

#[test]
fn imperial_leap_year() {
    let value = progress(2583, 12, 30, I);

    assert!(value.leap_year);
    assert_eq!(value.total, 366);
    assert_eq!(value.remaining, 0);
}

#[test]
fn first_day_of_year() {
    for (calendar, year) in [(S, 1405), (I, 2585), (G, 2026)] {
        let value = progress(year, 1, 1, calendar);

        assert_eq!(value.elapsed, 1);
        assert_eq!(value.remaining, 364);
    }
}

#[test]
fn last_day_of_year() {
    for (calendar, year, day) in [(S, 1405, 29), (I, 2585, 29), (G, 2026, 31)] {
        let value = progress(year, 12, day, calendar);

        assert_eq!(value.remaining, 0);
        assert!((value.percentage - 100.0).abs() < 1e-10);
    }
}

#[test]
fn percentage_accuracy() {
    let solar = progress(1405, 9, 14, S);
    let gregorian = progress(2026, 12, 4, G);

    assert!((solar.percentage - 71.2328767).abs() < 0.0001);
    assert!((gregorian.percentage - 92.6027397).abs() < 0.0001);
}

#[test]
fn progress_bar_cells() {
    let value = progress(1405, 9, 14, S);

    assert_eq!(value.filled_cells(100), 71);
    assert_eq!(value.filled_cells(0), 0);
    assert_eq!(value.filled_cells(10), 7);
}

#[test]
fn invalid_date_rejected() {
    let date = Date {
        year: 1405,
        month: 12,
        day: 30,
    };

    assert!(YearProgress::calculate(&date, S).is_none());
}

#[test]
fn independent_timezone_progress() {
    let snapshot = TodaySnapshot::at(sample_timestamp()).unwrap();

    let solar = snapshot.year_progress(S).unwrap();
    let imperial = snapshot.year_progress(I).unwrap();
    let gregorian = snapshot.year_progress(G).unwrap();

    assert_eq!(solar.remaining, 105);
    assert_eq!(imperial.remaining, 105);
    assert_eq!(gregorian.remaining, 27);

    assert_eq!(solar.elapsed, imperial.elapsed);
    assert_ne!(solar.elapsed, gregorian.elapsed);
}
