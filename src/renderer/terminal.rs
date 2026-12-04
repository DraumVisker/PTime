use std::io::{self, IsTerminal};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalSize {
    pub columns: usize,
    pub rows: usize,
}

impl Default for TerminalSize {
    fn default() -> Self {
        Self {
            columns: 80,
            rows: 24,
        }
    }
}

pub fn is_interactive() -> bool {
    io::stdout().is_terminal()
        && std::env::var("TERM")
            .map(|term| term != "dumb")
            .unwrap_or(false)
}

pub fn parse_terminal_size(text: &str) -> Option<TerminalSize> {
    let mut parts = text.split_whitespace();

    let rows: usize = parts.next()?.parse().ok()?;
    let columns: usize = parts.next()?.parse().ok()?;

    if rows == 0 || columns == 0 || parts.next().is_some() {
        return None;
    }

    if rows > 10000 || columns > 10000 {
        return None;
    }

    Some(TerminalSize { columns, rows })
}

pub fn terminal_size() -> Option<TerminalSize> {
    if !is_interactive() {
        return None;
    }

    let terminal = std::fs::File::open("/dev/tty").ok()?;

    let output = Command::new("/usr/bin/stty")
        .arg("size")
        .stdin(Stdio::from(terminal))
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let text = std::str::from_utf8(&output.stdout).ok()?;

    parse_terminal_size(text)
}
