use super::{Event, EventCategory, all_events};

pub(crate) fn normalize(text: &str) -> String {
    text.to_lowercase()
        .replace('ي', "ی")
        .replace('ك', "ک")
        .replace(['\u{200c}', '\u{200d}', '\u{0640}'], "")
        .chars()
        .filter(|ch| !matches!(ch, '\u{064b}'..='\u{065f}' | '\u{0670}'))
        .collect::<String>()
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

#[cfg(test)]
mod normalization_tests {
    use super::*;
    #[test]
    fn decorated_persian_query() {
        assert_eq!(normalize("مهـرگَان"), "مهرگان");
        assert!(
            search_events("مهـرگان", None)
                .iter()
                .any(|e| e.name_fa == "مهرگان")
        );
    }
}
