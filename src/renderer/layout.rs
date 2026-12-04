use super::colors;

pub fn visible_width(text: &str) -> usize {
    let mut chars = text.chars();
    let mut width = 0;

    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.next() == Some('[') {
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            }

            continue;
        }

        if !ch.is_control() && !matches!(ch, '\u{200c}' | '\u{200d}') {
            width += 1;
        }
    }

    width
}

pub fn pad_right(text: &str, width: usize) -> String {
    format!(
        "{text}{}",
        " ".repeat(width.saturating_sub(visible_width(text)))
    )
}

pub fn center_text(text: &str, width: usize) -> String {
    let remaining = width.saturating_sub(visible_width(text));
    let left = remaining / 2;
    let right = remaining - left;

    format!("{}{text}{}", " ".repeat(left), " ".repeat(right))
}

pub fn boxed_panel(title: &str, lines: &[String], width: usize, colored: bool) -> String {
    let inner = width.saturating_sub(2);

    let gold = |text: &str| colors::paint(text, colors::GOLD, colored);

    let edge = gold("│");

    let mut output = Vec::new();

    output.push(gold(&format!("╭{}╮", "─".repeat(inner))));

    if !title.is_empty() {
        output.push(format!("{edge}{}{edge}", center_text(&gold(title), inner)));

        output.push(gold(&format!("├{}┤", "─".repeat(inner))));
    }

    for line in lines {
        output.push(format!("{edge}{}{edge}", pad_right(line, inner)));
    }

    output.push(gold(&format!("╰{}╯", "─".repeat(inner))));

    output.join("\n")
}

pub fn join_columns(left: &str, right: &str, gap: usize) -> String {
    let left_lines: Vec<&str> = left.lines().collect();
    let right_lines: Vec<&str> = right.lines().collect();

    let left_width = left_lines
        .iter()
        .map(|line| visible_width(line))
        .max()
        .unwrap_or(0);

    let right_width = right_lines
        .iter()
        .map(|line| visible_width(line))
        .max()
        .unwrap_or(0);

    let height = left_lines.len().max(right_lines.len());

    let mut output = Vec::new();

    for row in 0..height {
        let left = left_lines.get(row).copied().unwrap_or("");
        let right = right_lines.get(row).copied().unwrap_or("");

        output.push(format!(
            "{}{}{}",
            pad_right(left, left_width),
            " ".repeat(gap),
            pad_right(right, right_width)
        ));
    }

    output.join("\n")
}

pub fn center_dashboard(text: &str, columns: usize, rows: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();

    let content_width = lines
        .iter()
        .map(|line| visible_width(line))
        .max()
        .unwrap_or(0);

    let left = columns.saturating_sub(content_width) / 2;
    let top = rows.saturating_sub(lines.len() + 1) / 2;

    let indentation = " ".repeat(left);

    let body = lines
        .iter()
        .map(|line| format!("{indentation}{line}"))
        .collect::<Vec<_>>()
        .join("\n");

    format!("{}{body}", "\n".repeat(top))
}
