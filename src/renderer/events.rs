use crate::events::{events_on, holidays_on, upcoming_events};
use crate::{Calendar, Date};

pub fn event_lines(date: &Date, calendar: Calendar, persian: bool) -> Vec<String> {
    let mut lines = Vec::new();

    lines.push(if persian {
        "مناسبت‌های امروز".to_owned()
    } else {
        "Today's Events".to_owned()
    });

    let events = events_on(date, calendar);
    let holidays = holidays_on(date, calendar);

    if events.is_empty() && holidays.is_empty() {
        lines.push(if persian {
            "مناسبتی ثبت نشده است".to_owned()
        } else {
            "No recorded events".to_owned()
        });
    }

    for event in events {
        lines.push(format!(
            "◆ {}",
            if persian {
                event.name_fa
            } else {
                event.name_en
            }
        ));
    }

    for holiday in holidays {
        lines.push(format!(
            "★ {}",
            if persian {
                holiday.name_fa
            } else {
                holiday.name_en
            }
        ));
    }

    lines.push(String::new());

    lines.push(if persian {
        "مناسبت‌های پیش رو".to_owned()
    } else {
        "Upcoming Events".to_owned()
    });

    if let Some(entries) = upcoming_events(date, calendar, 366) {
        for entry in entries.iter().filter(|entry| entry.days_until > 0).take(3) {
            for event in &entry.events {
                let name = if persian {
                    event.name_fa
                } else {
                    event.name_en
                };

                lines.push(format!(
                    "{} · {} {}",
                    name,
                    entry.days_until,
                    if persian { "روز دیگر" } else { "days" },
                ));
            }

            for holiday in &entry.holidays {
                let name = if persian {
                    holiday.name_fa
                } else {
                    holiday.name_en
                };

                lines.push(format!(
                    "★ {} · {} {}",
                    name,
                    entry.days_until,
                    if persian { "روز دیگر" } else { "days" },
                ));
            }
        }
    }

    if persian {
        for line in &mut lines {
            *line = line
                .chars()
                .map(|ch| match ch.to_digit(10) {
                    Some(digit) => char::from_u32(0x06F0 + digit).unwrap_or(ch),
                    None => ch,
                })
                .collect();
        }
    }

    lines
}
