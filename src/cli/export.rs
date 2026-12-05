//! Structured CLI output. Never apply terminal shaping to serialized data.
use serde_json::{Value, json};
use std::cell::Cell;
use std::collections::BTreeSet;
use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Json,
    Jsonl,
    Csv,
    Xml,
    Yaml,
    Toml,
    Ics,
}
thread_local! { static OUTPUT: Cell<Format> = const { Cell::new(Format::Json) }; }

pub fn set(name: &str) -> Result<(), String> {
    let mode = match name {
        "json" => Format::Json,
        "jsonl" => Format::Jsonl,
        "csv" => Format::Csv,
        "xml" => Format::Xml,
        "yaml" | "yml" => Format::Yaml,
        "toml" => Format::Toml,
        "ics" => Format::Ics,
        _ => return Err("Unsupported format: text, json, jsonl, csv, xml, yaml, toml, ics".into()),
    };
    OUTPUT.set(mode);
    Ok(())
}

pub fn reformat(text: &str) -> Result<String, String> {
    if OUTPUT.get() == Format::Json {
        return Ok(text.to_owned());
    }
    let value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    serialize(&value)
}

// A day in an upcoming response carries the envelope's metadata.
fn records(value: &Value) -> Vec<Value> {
    if let Some(items) = value.as_array() {
        return items.clone();
    }
    if let Some(days) = value.get("days").and_then(Value::as_array) {
        return days
            .iter()
            .map(|day| {
                let mut item = day.clone();
                if let Some(calendar) = value.get("calendar") {
                    item["calendar"] = calendar.clone();
                }
                if let Some(complete) = value.get("catalog_complete") {
                    item["catalog_complete"] = complete.clone();
                }
                item
            })
            .collect();
    }
    vec![value.clone()]
}

fn csv_cell(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}
fn csv(value: &Value) -> String {
    let rows = records(value);
    let keys: BTreeSet<_> = rows
        .iter()
        .filter_map(Value::as_object)
        .flat_map(|row| row.keys().cloned())
        .collect();
    if keys.is_empty() {
        return String::new();
    }
    let mut result = keys
        .iter()
        .map(|key| csv_cell(key))
        .collect::<Vec<_>>()
        .join(",");
    for row in rows {
        result.push('\n');
        result.push_str(
            &keys
                .iter()
                .map(|key| {
                    let value = &row[key];
                    csv_cell(&match value {
                        Value::Null => String::new(),
                        Value::String(s) => s.clone(),
                        _ => value.to_string(),
                    })
                })
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    result
}

fn xml_escape(text: &str) -> String {
    let mut out = String::new();
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\t' | '\r' | '\n' => out.push(ch),
            c if c < '\u{20}' || matches!(c, '\u{fffe}' | '\u{ffff}') => out.push('\u{fffd}'),
            c => out.push(c),
        }
    }
    out
}
fn xml_node(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            out.push_str("<object>");
            for (key, value) in map {
                let _ = write!(out, "<field name=\"{}\">", xml_escape(key));
                xml_node(value, out);
                out.push_str("</field>");
            }
            out.push_str("</object>");
        }
        Value::Array(values) => {
            out.push_str("<array>");
            for value in values {
                out.push_str("<item>");
                xml_node(value, out);
                out.push_str("</item>");
            }
            out.push_str("</array>");
        }
        Value::Null => out.push_str("<null/>"),
        Value::String(s) => {
            let _ = write!(out, "<string>{}</string>", xml_escape(s));
        }
        Value::Bool(v) => {
            let _ = write!(out, "<boolean>{v}</boolean>");
        }
        Value::Number(v) => {
            let _ = write!(out, "<number>{v}</number>");
        }
    }
}

// TOML 1.0 inline values; object nulls are omitted because TOML has no null.
fn toml_value(value: &Value) -> Result<String, String> {
    match value {
        Value::Null => Err("TOML cannot represent null array elements; use JSON".into()),
        Value::Object(map) => {
            let fields = map
                .iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(key, value)| Ok(format!("{} = {}", json!(key), toml_value(value)?)))
                .collect::<Result<Vec<_>, String>>()?;
            Ok(format!("{{ {} }}", fields.join(", ")))
        }
        Value::Array(items) => Ok(format!(
            "[{}]",
            items
                .iter()
                .map(toml_value)
                .collect::<Result<Vec<_>, _>>()?
                .join(", ")
        )),
        _ => Ok(value.to_string()),
    }
}

fn ics_text(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\\n")
        .replace(';', "\\;")
        .replace(',', "\\,")
}
fn ics_line(out: &mut String, line: &str) {
    let mut len = 0;
    for ch in line.chars() {
        if len + ch.len_utf8() > 75 {
            out.push_str("\r\n ");
            len = 1;
        }
        out.push(ch);
        len += ch.len_utf8();
    }
    out.push_str("\r\n");
}
fn ics(value: &Value) -> Result<String, String> {
    let calendar = value
        .get("calendar")
        .and_then(Value::as_str)
        .and_then(ptime::config::parse_calendar)
        .ok_or("ICS requires events or upcoming with a calendar")?;
    let stamp = chrono::Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let mut out = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//PTime//Persian Heritage Calendar//EN\r\nCALSCALE:GREGORIAN\r\n",
    );
    for day in records(value) {
        let date = super::parser::parse_date(day["date"].as_str().ok_or("Missing event date")?)?;
        let date = ptime::convert(&date, calendar, ptime::Calendar::Gregorian)
            .ok_or("Date not convertible to Gregorian")?;
        if !(1..=9999).contains(&date.year) {
            return Err("ICS supports Gregorian years 1..9999".into());
        }
        let date = format!("{:04}{:02}{:02}", date.year, date.month, date.day);
        for (kind, key) in [("event", "events"), ("holiday", "holidays")] {
            if let Some(entries) = day[key].as_array() {
                for (index, event) in entries.iter().enumerate() {
                    let id = event["id"]
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| format!("{kind}-{index}"));
                    let name = event["name_en"].as_str().unwrap_or("Recorded occasion");
                    let fa = event["name_fa"].as_str().unwrap_or("");
                    let source = event["source"].as_str().unwrap_or("");
                    for line in [
                        "BEGIN:VEVENT".to_owned(),
                        format!("UID:{id}-{date}@ptime"),
                        format!("DTSTAMP:{stamp}"),
                        format!("DTSTART;VALUE=DATE:{date}"),
                        format!("SUMMARY:{}", ics_text(name)),
                        format!(
                            "DESCRIPTION:{}",
                            ics_text(&format!(
                                "{fa}\nSource: {source}\nSelected catalog; not a complete legal calendar."
                            ))
                        ),
                        "END:VEVENT".to_owned(),
                    ] {
                        ics_line(&mut out, &line);
                    }
                }
            }
        }
    }
    // The CLI's println supplies the final LF; preserve the preceding CR.
    out.push_str("END:VCALENDAR\r");
    Ok(out)
}

pub fn serialize(value: &Value) -> Result<String, String> {
    match OUTPUT.get() {
        Format::Json => serde_json::to_string_pretty(value).map_err(|e| e.to_string()),
        Format::Jsonl => Ok(records(value)
            .iter()
            .map(Value::to_string)
            .collect::<Vec<_>>()
            .join("\n")),
        Format::Csv => Ok(csv(value)),
        Format::Xml => {
            let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?><ptime>");
            xml_node(value, &mut out);
            out.push_str("</ptime>");
            Ok(out)
        }
        // JSON flow syntax is valid YAML 1.2. No new dependencies are needed.
        Format::Yaml => Ok(format!(
            "---\n{}\n...",
            serde_json::to_string_pretty(value).map_err(|e| e.to_string())?
        )),
        Format::Toml => Ok(format!("data = {}", toml_value(value)?)),
        Format::Ics => ics(value),
    }
}
