use crate::{Calendar, Date};

use super::colors;
use super::language::RenderOptions;
use super::layout::*;
use super::royal::render_royal_responsive;
use super::terminal::{TerminalSize, parse_terminal_size};

fn sample_date() -> Date {
    Date {
        year: 1405,
        month: 9,
        day: 13,
    }
}

fn options() -> RenderOptions {
    RenderOptions::for_calendar(Calendar::SolarHijri).without_colors()
}

#[test]
fn test_visible_width_plain() {
    assert_eq!(visible_width("PTime"), 5);
    assert_eq!(visible_width("۱۴۰۵"), 4);
}

#[test]
fn test_visible_width_ansi() {
    let text = colors::paint("PTime", colors::GOLD, true);

    assert_eq!(visible_width(&text), 5);
}

#[test]
fn test_pad_right() {
    assert_eq!(pad_right("abc", 6), "abc   ");
    assert_eq!(pad_right("abc", 2), "abc");
}

#[test]
fn test_center_text() {
    assert_eq!(center_text("abc", 7), "  abc  ");
    assert_eq!(center_text("abc", 8), "  abc   ");
}

#[test]
fn test_box_width() {
    let panel = boxed_panel("PTime", &["Calendar".to_owned()], 40, false);

    assert!(panel.lines().all(|line| visible_width(line) == 40));
}

#[test]
fn test_colored_box_width() {
    let text = colors::paint("Calendar", colors::GREEN, true);

    let panel = boxed_panel("PTime", &[text], 40, true);

    assert!(panel.lines().all(|line| visible_width(line) == 40));
}

#[test]
fn test_join_columns() {
    let left = "abc\ndef";
    let right = "123";

    let joined = join_columns(left, right, 2);

    assert_eq!(joined, "abc  123\ndef     ");
}

#[test]
fn test_dashboard_centering() {
    let centered = center_dashboard("1234567890", 40, 20);

    let line = centered
        .lines()
        .find(|line| line.contains("1234567890"))
        .unwrap();

    assert_eq!(line.len() - line.trim_start().len(), 15);
}

#[test]
fn test_terminal_size_parser() {
    assert_eq!(
        parse_terminal_size("40 120\n"),
        Some(TerminalSize {
            columns: 120,
            rows: 40,
        })
    );

    assert!(parse_terminal_size("0 120").is_none());
    assert!(parse_terminal_size("40 0").is_none());
    assert!(parse_terminal_size("invalid").is_none());
    assert!(parse_terminal_size("40 120 50").is_none());
}

#[test]
fn test_wide_dashboard() {
    let output =
        render_royal_responsive(&sample_date(), Calendar::SolarHijri, &options(), 120).unwrap();

    let maximum = output.lines().map(visible_width).max().unwrap();

    assert_eq!(maximum, 82);
    assert!(output.contains("[13]"));
    assert!(output.contains("70.96%"));
}

#[test]
fn test_narrow_dashboard() {
    let output =
        render_royal_responsive(&sample_date(), Calendar::SolarHijri, &options(), 60).unwrap();

    assert!(output.lines().all(|line| visible_width(line) <= 40));

    assert!(output.contains("1405/09/13"));
}

#[test]
fn test_compact_dashboard() {
    for width in [1, 10, 20, 30, 41] {
        let output =
            render_royal_responsive(&sample_date(), Calendar::SolarHijri, &options(), width)
                .unwrap();

        assert!(output.lines().all(|line| visible_width(line) <= width));
    }
}
