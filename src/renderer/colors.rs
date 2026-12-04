pub const RESET: &str = "\x1b[0m";
pub const BOLD: &str = "\x1b[1m";

pub const GOLD: &str = "\x1b[38;2;217;185;107m";
pub const GREEN: &str = "\x1b[38;2;100;201;154m";
pub const CYAN: &str = "\x1b[38;2;116;190;207m";
pub const RED: &str = "\x1b[38;2;230;124;118m";
pub const YELLOW: &str = "\x1b[38;2;227;201;120m";
pub const IVORY: &str = "\x1b[38;2;220;228;223m";
pub const DIM: &str = "\x1b[2m";

pub const HIGHLIGHT: &str = "\x1b[1;38;2;17;23;21;48;2;217;185;107m";

pub fn paint(text: &str, style: &str, enabled: bool) -> String {
    if enabled {
        format!("{style}{text}{RESET}")
    } else {
        text.to_owned()
    }
}
