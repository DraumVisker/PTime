use ptime::{Calendar, TodaySnapshot};
fn main() {
    let snapshot = TodaySnapshot::now().expect("current time");
    for calendar in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        let progress = snapshot.year_progress(calendar).expect("year progress");
        println!("{:?}: {} days remaining", calendar, progress.remaining);
    }
}
