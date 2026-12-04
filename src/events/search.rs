use super::{Event, EventCategory, all_events};

fn normalize(text: &str) -> String {
    text.to_lowercase()
        .replace('ي', "ی")
        .replace('ك', "ک")
        .replace('\u{200c}', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn search_events(query: &str, category: Option<EventCategory>) -> Vec<&'static Event> {
    let query = normalize(query);
    all_events()
        .iter()
        .filter(|event| {
            category.is_none_or(|value| event.category == value)
                && [
                    event.id,
                    event.name_en,
                    event.name_fa,
                    event.description_en,
                    event.description_fa,
                ]
                .iter()
                .any(|field| normalize(field).contains(&query))
        })
        .collect()
}
