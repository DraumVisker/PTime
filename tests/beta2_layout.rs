use ptime::renderer::{
    language::RenderOptions,
    layout::visible_width,
    royal::{fit_live_dashboard, render_today_snapshot},
};
use ptime::{Calendar, TodaySnapshot};

#[test]
fn constrained_royal_preserves_calendar_separators() {
    let snapshot = TodaySnapshot::at(1796450400).unwrap();
    let calendar = Calendar::SolarHijri;
    for options in [
        RenderOptions::for_calendar(calendar).without_colors(),
        RenderOptions::for_calendar(calendar)
            .persian()
            .without_colors(),
    ] {
        let date = snapshot.date(calendar);
        let base = render_today_snapshot(&snapshot, calendar, &options, 120).unwrap();
        let rows = base.lines().count() - 1;
        let fitted =
            fit_live_dashboard(&base, date, calendar, &options, Some(&snapshot), 120, rows);
        assert!(fitted.contains('╭'));
        assert!(fitted.lines().count() <= rows);
        let paired = |line: &&str| line.matches('│').count() == 4;
        assert_eq!(
            base.lines().filter(paired).collect::<Vec<_>>(),
            fitted.lines().filter(paired).collect::<Vec<_>>()
        );
    }
}

#[test]
fn footer_and_events_fit_wide_terminal() {
    let snapshot = TodaySnapshot::at(1796450400).unwrap();
    let calendar = Calendar::SolarHijri;
    let options = RenderOptions::for_calendar(calendar).without_colors();
    let date = snapshot.date(calendar);
    let base = render_today_snapshot(&snapshot, calendar, &options, 120).unwrap();
    let fitted = fit_live_dashboard(&base, date, calendar, &options, Some(&snapshot), 120, 100);
    assert!(fitted.contains("Events & Holidays"));
    assert!(fitted.lines().all(|line| visible_width(line) <= 82));
    let footer = fitted
        .lines()
        .find(|line| line.contains("Persian Calendar & History"))
        .unwrap();
    assert_eq!(visible_width(footer), 82);
    assert!(footer.starts_with(' '));
}
