use ptime::renderer::{
    language::RenderOptions,
    layout::center_dashboard,
    royal::{render_royal_responsive, render_today_snapshot},
    terminal::terminal_size,
};
use ptime::{Calendar, Date, TodaySnapshot};
use std::io::{self, IsTerminal, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

struct TerminalGuard(String);
impl TerminalGuard {
    fn enter() -> Result<Self, String> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err("TUI requires an interactive terminal".into());
        }
        let output = Command::new("stty")
            .arg("-g")
            .stdin(Stdio::inherit())
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err("Cannot read terminal settings".into());
        }
        let guard = Self(
            String::from_utf8(output.stdout)
                .map_err(|e| e.to_string())?
                .trim()
                .to_owned(),
        );
        let status = Command::new("stty")
            .args(["-icanon", "-echo", "-isig", "min", "1", "time", "0"])
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("Cannot configure terminal".into());
        }
        print!("\x1b[?1049h\x1b[?25l");
        Ok(guard)
    }
}
impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = Command::new("stty").arg(&self.0).status();
        print!("\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
    }
}

pub fn run(mut calendar: Calendar, mut options: RenderOptions) -> Result<(), String> {
    let _guard = TerminalGuard::enter()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let Ok(mut input) = std::fs::File::open("/dev/tty") else {
            return;
        };
        let mut byte = [0];
        while input.read_exact(&mut byte).is_ok() {
            if tx.send(byte[0]).is_err() {
                break;
            }
        }
    });
    let mut selected: Option<Date> = None;
    loop {
        let snapshot = TodaySnapshot::now().ok_or("Time unavailable")?;
        let date = selected.as_ref().unwrap_or_else(|| snapshot.date(calendar));
        let size = terminal_size().unwrap_or_default();
        let output = if selected.is_some() {
            render_royal_responsive(date, calendar, &options, size.columns)
        } else {
            render_today_snapshot(&snapshot, calendar, &options, size.columns)
        }
        .ok_or("Unable to render calendar")?;
        let output = ptime::renderer::royal::fit_live_dashboard(
            &output,
            date,
            calendar,
            &options,
            if selected.is_none() {
                Some(&snapshot)
            } else {
                None
            },
            size.columns,
            size.rows.saturating_sub(2),
        );
        let hint = "h/l day | j/k month | c calendar | t today | q quit";
        let width = output
            .lines()
            .map(ptime::renderer::layout::visible_width)
            .max()
            .unwrap_or(0);
        let output = if hint.len() <= size.columns {
            format!(
                "{output}\n{}",
                ptime::renderer::layout::center_text(hint, width)
            )
        } else {
            output
        };
        print!(
            "\x1b[H\x1b[2J{}",
            center_dashboard(&output, size.columns, size.rows)
        );
        io::stdout().flush().map_err(|e| e.to_string())?;
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(b'q' | 3) => return Ok(()),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err("Terminal input disconnected".to_owned());
            }
            Ok(b't') => selected = None,
            Ok(b'c') => {
                let next = match calendar {
                    Calendar::SolarHijri => Calendar::Imperial,
                    Calendar::Imperial => Calendar::Gregorian,
                    Calendar::Gregorian => Calendar::SolarHijri,
                };
                selected = selected
                    .as_ref()
                    .and_then(|date| ptime::convert(date, calendar, next));
                calendar = next;
                options.week_start = RenderOptions::for_calendar(calendar).week_start;
            }
            Ok(b'h') => selected = ptime::add_days(date, -1, calendar),
            Ok(b'l') => selected = ptime::add_days(date, 1, calendar),
            Ok(b'j') => selected = ptime::add_months(date, 1, calendar),
            Ok(b'k') => selected = ptime::add_months(date, -1, calendar),
            _ => {}
        }
    }
}
