use ptime::{Calendar, Date};
use serde_json::{Value, json};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn path() -> Result<std::path::PathBuf, String> {
    Ok(ptime::config::config_path()
        .map_err(|e| e.to_string())?
        .with_file_name("personal.json"))
}

fn load(path: &Path) -> Result<Vec<Value>, String> {
    match fs::read_to_string(path) {
        Ok(data) => serde_json::from_str(&data).map_err(|e| e.to_string()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e.to_string()),
    }
}

fn save(path: &Path, rows: &[Value]) -> Result<(), String> {
    let parent = path.parent().ok_or("Invalid personal calendar path")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let temporary = parent.join(format!(".personal-{}.tmp", std::process::id()));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary).map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        serde_json::to_writer_pretty(&mut file, rows).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&temporary, path).map_err(|e| e.to_string())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub fn run(parts: &[&str], calendar: Calendar, json_output: bool) -> Result<(), String> {
    let path = path()?;
    let mut rows = load(&path)?;
    match parts {
        ["list"] => {
            if json_output {
                println!(
                    "{}",
                    super::export::reformat(
                        &serde_json::to_string_pretty(&rows).map_err(|e| e.to_string())?
                    )?
                );
            } else {
                for row in rows {
                    let date = row["jdn"]
                        .as_i64()
                        .and_then(|jdn| ptime::from_jdn(jdn, calendar));
                    let date = date
                        .as_ref()
                        .map(|d: &Date| format!("{:04}/{:02}/{:02}", d.year, d.month, d.day))
                        .unwrap_or_else(|| "Out of range".into());
                    println!(
                        "{} | {} | {}",
                        row["id"],
                        date,
                        row["title"].as_str().unwrap_or("")
                    );
                }
            }
        }
        ["add", date, title] => {
            if title.trim().is_empty() || title.chars().any(char::is_control) {
                return Err("Invalid event title".into());
            }
            let date = super::parser::parse_date(date)?;
            let jdn = ptime::to_jdn(&date, calendar).ok_or("Invalid date")?;
            let id = rows
                .iter()
                .filter_map(|row| row["id"].as_u64())
                .max()
                .unwrap_or(0)
                .checked_add(1)
                .ok_or("ID overflow")?;
            rows.push(json!({"id":id,"jdn":jdn,"title":title}));
            save(&path, &rows)?;
            println!("Saved personal event {id}");
        }
        ["remove", id] => {
            let id = super::parser::number::<u64>(id)?;
            let old = rows.len();
            rows.retain(|row| row["id"].as_u64() != Some(id));
            if old == rows.len() {
                return Err("Personal event not found".into());
            }
            save(&path, &rows)?;
            println!("Removed personal event {id}");
        }
        _ => {
            return Err("Use personal list, personal add DATE TITLE, or personal remove ID".into());
        }
    }
    Ok(())
}
