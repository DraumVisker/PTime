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

/// Color palette for a rendering scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Royal,
    Dracula,
}

impl Theme {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "royal" => Some(Self::Royal),
            "dracula" => Some(Self::Dracula),
            _ => None,
        }
    }

    fn style(self, style: &str) -> &str {
        if self == Self::Royal {
            return style;
        }
        match style {
            GOLD => "\x1b[38;2;189;147;249m",
            GREEN => "\x1b[38;2;80;250;123m",
            CYAN => "\x1b[38;2;139;233;253m",
            RED => "\x1b[38;2;255;85;85m",
            YELLOW => "\x1b[38;2;241;250;140m",
            IVORY => "\x1b[38;2;248;248;242m",
            HIGHLIGHT => "\x1b[1;38;2;40;42;54;48;2;189;147;249m",
            _ => style,
        }
    }
}

thread_local! {
    static ACTIVE_THEME: std::cell::Cell<Theme> = const { std::cell::Cell::new(Theme::Royal) };
}

/// Apply a palette on the current thread until the closure returns.
/// Nested scopes and unwinding restore the previous palette.
pub fn with_theme<T>(theme: Theme, render: impl FnOnce() -> T) -> T {
    struct Restore(Theme);
    impl Drop for Restore {
        fn drop(&mut self) {
            ACTIVE_THEME.with(|active| active.set(self.0));
        }
    }
    let _restore = Restore(ACTIVE_THEME.with(|active| active.replace(theme)));
    render()
}

pub fn paint(text: &str, style: &str, enabled: bool) -> String {
    if enabled {
        ACTIVE_THEME.with(|active| {
            let style = active.get().style(style);
            format!("{style}{text}{RESET}")
        })
    } else {
        text.to_owned()
    }
}
