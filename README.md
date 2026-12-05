<div align="center">

# PTime · Persian Time

**Persian Calendar, History & Civilization**

*Inside Your Terminal.*

[![Release](https://img.shields.io/github/v/release/DraumVisker/PTime?include_prereleases)](https://github.com/DraumVisker/PTime/releases) [![CI](https://github.com/DraumVisker/PTime/actions/workflows/ci.yml/badge.svg)](https://github.com/DraumVisker/PTime/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE) [![Crates.io](https://img.shields.io/crates/v/persian-time?cacheSeconds=300)](https://crates.io/crates/persian-time)

[English](https://github.com/DraumVisker/PTime/blob/main/README.md) · [فارسی](https://github.com/DraumVisker/PTime/blob/main/README.fa.md)

<img src="assets/screenshots/royal-dashboard.png" alt="Actual PTime Royal dashboard showing three calendars, annual progress and upcoming festivals" width="720">

*Real dashboard capture from the beta development series.*

</div>

## Features

- Solar Hijri (Jalali), Shahanshahi (Imperial Iranian) and Gregorian dates, conversion and arithmetic.
- Live Tehran and UTC clocks; independent year progress and leap-year calculations.
- Royal and Dracula palettes, bilingual text, persistent configuration and terminal navigation.
- Selected Iranian festivals, historical chronology and pre-1979 occasions, with source references.
- Personal calendar, estimated March equinox, structured exports and a Rust library.
- Offline operation after installation. No lunar calendar engine.

## Installation

Linux x86_64 binaries: [GitHub Releases](https://github.com/DraumVisker/PTime/releases). Download the corresponding archive and `SHA256SUMS`, verify it, extract it, then use `install -Dm755 ptime "$HOME/.local/bin/ptime"` from the extracted directory. Ensure `~/.local/bin` is on PATH.

From source (Rust with edition 2024 support):

```sh
git clone https://github.com/DraumVisker/PTime.git
cd PTime
cargo install --path . --locked
```

Once published to crates.io:

```sh
cargo install persian-time --locked
```

The repository remains **PTime**; the registry package is **persian-time**; the executable and library are **ptime**.

## Quick start

```sh
ptime
ptime --lang fa --theme dracula
ptime --date-only
ptime tui
ptime convert 2026/12/05 --from gregorian --to solar
ptime events 1405/09/30 -c solar
ptime upcoming --days 365 --lang fa
ptime history pahlavi
ptime search "مهرگان" --lang fa
ptime equinox 2027
ptime config set theme dracula
ptime config show
```

Ctrl+C exits live mode. TUI: `h/l` day, `j/k` month, `c` calendar, `t` today, `q` quit. `--once` prints a snapshot. On Kitty and Alacritty, visual shaping is used for interactive Persian; set `PTIME_RTL=native` or `PTIME_RTL=visual` to override. Piped output defaults to logical Unicode.

## Machine-readable outputs

```sh
ptime today --format json
ptime today --format csv
ptime history achaemenid --format jsonl
ptime history --format xml
ptime events 1405/09/30 -c solar --format yaml
ptime today --format toml
ptime upcoming --days 365 --format ics > heritage.ics
```

Formats apply to JSON-capable read commands; month/year and interactive TUI remain visual. `--json` remains an alias. CSV for today retains three rows; nested values in other CSV exports are JSON strings. JSONL emits one object per record; YAML uses JSON-compatible flow syntax; TOML wraps data under `data` and omits null object fields. ICS emits selected all-day events in Gregorian dates; it is not an authoritative holiday calendar. Machine output uses logical Unicode, not terminal-shaped text.

## Rust library

After registry publication, add `ptime = { package = "persian-time", version = "0.1" }` to dependencies (use the explicit prerelease version during RC testing).

```rust
use ptime::{Calendar, TodaySnapshot};
fn main() {
    let snapshot = TodaySnapshot::now().expect("current date");
    let progress = snapshot.year_progress(Calendar::Imperial).unwrap();
    println!("{} days remaining", progress.remaining);
}
```

## Data and accuracy

The Shahanshahi year is the modern Solar Hijri year plus 1180, not a reconstruction of every ancient calendar. Historical records use signed BCE/CE years and year-only precision where appropriate. Festival dates are nominal conventions and may vary between communities. Holiday coverage is partial, not legal advice. Equinox estimates cover Gregorian 2005–2050; they do not establish an official calendar. Solar Hijri arithmetic uses a bounded model. Current-day Gregorian values use UTC; Iranian dates use Asia/Tehran unless explicitly overridden. Historical sources include [Encyclopaedia Iranica](https://www.iranicaonline.org/) and [UNESCO](https://ich.unesco.org/).

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo doc --locked --no-deps
cargo package --locked
```

Linux is the tested platform; other systems are not yet guaranteed, especially interactive terminal support. See [CHANGELOG](CHANGELOG.md), [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md).
