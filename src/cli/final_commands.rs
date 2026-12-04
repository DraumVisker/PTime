use super::parser::Arguments;
use serde_json::json;

pub fn history(args: &Arguments, query: &str, persian: bool) -> Result<(), String> {
    args.validate_options(&["--lang"], &["--json", "--no-color"])?;
    let records = ptime::history::search_history(query);
    if args.flag("--json") {
        let values: Vec<_> = records.iter().map(|r| json!({"id":r.id,"year":r.year.abs(),"year_era":if r.year<0 {"BCE"} else {"CE"},"precision":"year","period":r.era,"name_en":r.name_en,"name_fa":r.name_fa,"source":r.source})).collect();
        println!(
            "{}",
            serde_json::to_string_pretty(&values).map_err(|e| e.to_string())?
        );
    } else {
        if records.is_empty() {
            println!(
                "{}",
                if persian {
                    ptime::renderer::rtl::display_text("نتیجه‌ای ثبت نشده است")
                } else {
                    "No recorded results".to_owned()
                }
            );
        }
        for r in records {
            let name = if persian {
                ptime::renderer::rtl::display_text(r.name_fa)
            } else {
                r.name_en.to_owned()
            };
            let year = r.year.abs().to_string();
            let year = if persian {
                ptime::renderer::digits::format_number(
                    year,
                    ptime::renderer::language::Numerals::Persian,
                )
            } else {
                year
            };
            println!(
                "{} {} | {}",
                year,
                if r.year < 0 { "BCE" } else { "CE" },
                name
            );
        }
    }
    Ok(())
}
