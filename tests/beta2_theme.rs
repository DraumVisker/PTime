use ptime::renderer::colors::{self, Theme, with_theme};

#[test]
fn royal_default() {
    assert_eq!(
        colors::paint("x", colors::GOLD, true),
        format!("{}x{}", colors::GOLD, colors::RESET)
    );
}

#[test]
fn dracula_palette() {
    with_theme(Theme::Dracula, || {
        assert_eq!(
            colors::paint("x", colors::GOLD, true),
            "\x1b[38;2;189;147;249mx\x1b[0m"
        );
        assert_eq!(colors::paint("x", colors::GREEN, false), "x");
    });
}

#[test]
fn nested_theme_restores_palette() {
    with_theme(Theme::Dracula, || {
        let before = colors::paint("x", colors::GOLD, true);
        with_theme(Theme::Royal, || {
            assert_ne!(before, colors::paint("x", colors::GOLD, true))
        });
        assert_eq!(before, colors::paint("x", colors::GOLD, true));
    });
    assert!(colors::paint("x", colors::GOLD, true).starts_with(colors::GOLD));
}

#[test]
fn theme_parsing() {
    assert_eq!(Theme::parse("royal"), Some(Theme::Royal));
    assert_eq!(Theme::parse("dracula"), Some(Theme::Dracula));
    assert_eq!(Theme::parse("invalid"), None);
}

#[test]
fn cli_theme_and_no_color() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ptime"))
        .args(["--theme", "dracula", "--once", "--no-color"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(!output.stdout.contains(&27));
}

#[test]
fn cli_invalid_theme() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ptime"))
        .args(["--theme", "invalid", "--once"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}
