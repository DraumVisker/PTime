use ptime::events::{events_on, holidays_on, upcoming_events};
use ptime::renderer::rtl::display_text;
use ptime::{Calendar, Date};

use serde_json::json;

fn localize(text: &str, persian: bool) -> String {
    if !persian {
        return text.to_owned();
    }

    text.chars()
        .map(|ch| match ch.to_digit(10) {
            Some(digit) => char::from_u32(0x06F0 + digit).unwrap_or(ch),
            None => ch,
        })
        .collect()
}

fn date_string(date: &Date) -> String {
    format!("{:04}/{:02}/{:02}", date.year, date.month, date.day,)
}

pub fn show_events(
    date: &Date,
    calendar: Calendar,
    persian: bool,
    json_output: bool,
) -> Result<(), String> {
    let events = events_on(date, calendar);
    let holidays = holidays_on(date, calendar);

    if json_output {
        let value = json!({
            "date": date_string(date),
            "events": events.iter().map(|event| {
                json!({
                    "id": event.id,
                    "name_en": event.name_en,
                    "name_fa": event.name_fa,
                    "description_en": event.description_en,
                    "description_fa": event.description_fa,
                    "category": format!("{:?}", event.category),
                    "source": event.source,
                })
            }).collect::<Vec<_>>(),
            "holidays": holidays.iter().map(|holiday| {
                json!({
                    "name_en": holiday.name_en,
                    "name_fa": holiday.name_fa,
                    "source": holiday.source,
                })
            }).collect::<Vec<_>>(),
            "calendar": ptime::config::calendar_name(calendar),
            "catalog_complete": false,
        });

        println!(
            "{}",
            super::export::reformat(
                &serde_json::to_string_pretty(&value).map_err(|error| error.to_string())?
            )?
        );

        return Ok(());
    }

    let title = if persian {
        "مناسبت‌ها و تعطیلات"
    } else {
        "Events & Holidays"
    };

    println!("{}", display_text(title));
    println!("{}", localize(&date_string(date), persian));
    println!("{}", "─".repeat(40));

    if events.is_empty() && holidays.is_empty() {
        println!(
            "{}",
            display_text(if persian {
                "مناسبتی در کاتالوگ ثبت نشده است."
            } else {
                "No recorded events."
            })
        );
    }

    for event in events {
        if persian {
            println!("◆ {}", display_text(event.name_fa));
            println!("  {}", display_text(event.description_fa));
        } else {
            println!("◆ {}", event.name_en);
            println!("  {}", event.description_en);
        }
    }

    for holiday in holidays {
        if persian {
            println!(
                "★ {}",
                display_text(&format!("تعطیل رسمی: {}", holiday.name_fa))
            );
        } else {
            println!("★ Public holiday: {}", holiday.name_en);
        }
    }

    Ok(())
}

pub fn show_upcoming(
    date: &Date,
    calendar: Calendar,
    days: u32,
    persian: bool,
    json_output: bool,
) -> Result<(), String> {
    let entries = upcoming_events(date, calendar, days).ok_or("Invalid date or search range")?;

    if json_output {
        let result = entries
            .iter()
            .map(|entry| {
                json!({
                    "date": date_string(&entry.date),
                    "days_until": entry.days_until,
                    "events": entry.events.iter().map(|event| {
                        json!({
                            "id": event.id,
                            "name_en": event.name_en,
                            "name_fa": event.name_fa,
                            "source": event.source,
                        })
                    }).collect::<Vec<_>>(),
                    "holidays": entry.holidays.iter().map(|holiday| {
                        json!({
                            "name_en": holiday.name_en,
                            "name_fa": holiday.name_fa,
                            "source": holiday.source,
                        })
                    }).collect::<Vec<_>>(),
                })
            })
            .collect::<Vec<_>>();

        println!(
            "{}",
            super::export::reformat(
                &serde_json::to_string_pretty(&json!({
                    "calendar": ptime::config::calendar_name(calendar),
                "catalog_complete": false,
                    "days": result,
                }))
                .map_err(|error| error.to_string())?
            )?
        );

        return Ok(());
    }

    println!(
        "{}",
        display_text(if persian {
            "مناسبت‌های پیش رو"
        } else {
            "Upcoming Events"
        })
    );

    println!("{}", "─".repeat(40));

    for entry in entries {
        let offset = localize(&entry.days_until.to_string(), persian);

        let date = localize(&date_string(&entry.date), persian);

        if persian {
            println!("\n{date} | {offset} {}", display_text("روز دیگر"));
        } else {
            println!("\n{date} | In {offset} days");
        }

        for event in entry.events {
            println!(
                "  ◆ {}",
                display_text(if persian {
                    event.name_fa
                } else {
                    event.name_en
                })
            );
        }

        for holiday in entry.holidays {
            println!(
                "  ★ {}",
                display_text(if persian {
                    holiday.name_fa
                } else {
                    holiday.name_en
                })
            );
        }
    }

    Ok(())
}

pub fn show_search(
    query: &str,
    category: Option<&str>,
    persian: bool,
    json_output: bool,
) -> Result<(), String> {
    use ptime::EventCategory;
    let category = match category {
        None => None,
        Some("official") => Some(EventCategory::Official),
        Some("cultural") => Some(EventCategory::Cultural),
        Some("historical") => Some(EventCategory::Historical),
        Some("religious") => Some(EventCategory::Religious),
        Some("international") => Some(EventCategory::International),
        _ => return Err("Unsupported event category".to_owned()),
    };
    let events = ptime::search_events(query, category);
    if json_output {
        let rows: Vec<_> = events
            .iter()
            .map(|event| {
                json!({
                    "id": event.id, "name_en": event.name_en, "name_fa": event.name_fa,
                    "category": format!("{:?}", event.category), "source": event.source,
                })
            })
            .collect();
        println!(
            "{}",
            super::export::reformat(
                &serde_json::to_string_pretty(&rows).map_err(|error| error.to_string())?
            )?
        );
    } else {
        if events.is_empty() {
            println!(
                "{}",
                display_text(if persian {
                    "نتیجه‌ای یافت نشد"
                } else {
                    "No results"
                })
            );
        }
        for event in events {
            println!(
                "{} — {}",
                event.id,
                display_text(if persian {
                    event.name_fa
                } else {
                    event.name_en
                })
            );
        }
    }
    Ok(())
}
