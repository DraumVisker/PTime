use arabic_reshaper::arabic_reshape;
use unicode_bidi::{BidiInfo, Level};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RtlMode {
    Native,
    Visual,
}

pub fn detect_rtl_mode() -> RtlMode {
    match std::env::var("PTIME_RTL").as_deref() {
        Ok("native") => return RtlMode::Native,
        Ok("visual") => return RtlMode::Visual,
        _ => {}
    }

    use std::io::IsTerminal;
    if !std::io::stdout().is_terminal() {
        return RtlMode::Native;
    }

    let terminal = std::env::var("TERM")
        .unwrap_or_default()
        .to_ascii_lowercase();

    if terminal.contains("alacritty")
        || terminal.contains("kitty")
        || std::env::var_os("KITTY_WINDOW_ID").is_some()
        || std::env::var_os("ALACRITTY_SOCKET").is_some()
    {
        return RtlMode::Visual;
    }

    RtlMode::Native
}

pub fn contains_rtl(text: &str) -> bool {
    text.chars().any(|ch| {
        matches!(
            ch,
            '\u{0620}'..='\u{063f}'
                | '\u{0641}'..='\u{064a}'
                | '\u{066e}'..='\u{06d3}'
                | '\u{0750}'..='\u{077f}'
                | '\u{08a0}'..='\u{08ff}'
                | '\u{fb50}'..='\u{fdff}'
                | '\u{fe70}'..='\u{feff}'
        )
    })
}

pub fn shape_text(text: &str, mode: RtlMode) -> String {
    if mode == RtlMode::Native || !contains_rtl(text) {
        return text.to_owned();
    }

    let shaped = arabic_reshape(text);

    let bidi = BidiInfo::new(&shaped, Some(Level::rtl()));

    bidi.paragraphs
        .iter()
        .map(|paragraph| {
            bidi.reorder_line(paragraph, paragraph.range.clone())
                .into_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn display_text(text: &str) -> String {
    shape_text(text, detect_rtl_mode())
}
