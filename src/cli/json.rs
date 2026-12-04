use ptime::{Calendar, Date, TodaySnapshot, convert, day_of_week, timezone_name, to_jdn};

use ptime::calendar::calculations::{
    day_of_year, days_in_year, days_remaining_in_year, is_leap_year,
};

use ptime::config::calendar_name;

use serde_json::{Value, json};

pub fn date_string(date: &Date) -> String {
    format!("{:04}-{:02}-{:02}", date.year, date.month, date.day,)
}

fn optional_date(date: &Date, source: Calendar, target: Calendar) -> Option<String> {
    convert(date, source, target).map(|value| date_string(&value))
}

fn date_value(date: &Date, calendar: Calendar) -> Option<Value> {
    let ordinal = day_of_year(date, calendar)?;
    let total = days_in_year(date.year, calendar)?;

    let progress = f64::from(ordinal) * 100.0 / f64::from(total);

    Some(json!({
        "calendar": calendar_name(calendar),
        "date": date_string(date),

        "solar_hijri": optional_date(
            date, calendar, Calendar::SolarHijri,
        ),

        "imperial": optional_date(
            date, calendar, Calendar::Imperial,
        ),

        "gregorian": optional_date(
            date, calendar, Calendar::Gregorian,
        ),

        "weekday": day_of_week(
            date, calendar,
        )?.name_en(),

        "jdn": to_jdn(date, calendar)?,

        "leap_year": is_leap_year(
            date.year, calendar,
        )?,

        "day_of_year": ordinal,
        "days_in_year": total,

        "days_remaining":
            days_remaining_in_year(date, calendar)?,

        "year_progress":
            (progress * 100.0).round() / 100.0,
    }))
}

pub fn date_json(date: &Date, calendar: Calendar) -> Option<String> {
    serde_json::to_string_pretty(&date_value(date, calendar)?).ok()
}

pub fn snapshot_json(snapshot: &TodaySnapshot, calendar: Calendar) -> Option<String> {
    let mut value = date_value(snapshot.date(calendar), calendar)?;

    value["timestamp"] = json!(snapshot.timestamp);

    value["timezone"] = json!(timezone_name(calendar));

    value["time"] = json!(snapshot.clock(calendar).format());

    value["solar_hijri"] = json!(date_string(&snapshot.solar_hijri));

    value["imperial"] = json!(date_string(&snapshot.imperial));

    value["gregorian"] = json!(date_string(&snapshot.gregorian));

    value["timezones"] = json!({
        "solar_hijri": {
            "timezone": "Asia/Tehran",
            "time": snapshot.tehran_clock.format(),
            "offset": snapshot.tehran_clock.offset_string(),
            "weekday": day_of_week(
                &snapshot.solar_hijri,
                Calendar::SolarHijri,
            )?.name_en(),
            "jdn": to_jdn(
                &snapshot.solar_hijri,
                Calendar::SolarHijri,
            )?,
        },

        "imperial": {
            "timezone": "Asia/Tehran",
            "time": snapshot.tehran_clock.format(),
            "offset": snapshot.tehran_clock.offset_string(),
            "weekday": day_of_week(
                &snapshot.imperial,
                Calendar::Imperial,
            )?.name_en(),
            "jdn": to_jdn(
                &snapshot.imperial,
                Calendar::Imperial,
            )?,
        },

        "gregorian": {
            "timezone": "UTC",
            "time": snapshot.utc_clock.format(),
            "offset": snapshot.utc_clock.offset_string(),
            "weekday": day_of_week(
                &snapshot.gregorian,
                Calendar::Gregorian,
            )?.name_en(),
            "jdn": to_jdn(
                &snapshot.gregorian,
                Calendar::Gregorian,
            )?,
        },
    });

    for (key, target) in [
        ("solar_hijri", Calendar::SolarHijri),
        ("imperial", Calendar::Imperial),
        ("gregorian", Calendar::Gregorian),
    ] {
        let progress = snapshot.year_progress(target)?;

        value["timezones"][key]["year_progress"] = json!({
            "year": progress.year,
            "day_of_year": progress.elapsed,
            "days_in_year": progress.total,
            "days_remaining": progress.remaining,
            "percentage":
                (progress.percentage * 100.0).round() / 100.0,
            "leap_year": progress.leap_year,
        });
    }

    serde_json::to_string_pretty(&value).ok()
}
