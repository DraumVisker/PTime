# PTime (Persian Time)
Persian Calendar & History — Inside Your Terminal.

## Build and test

Requires Rust with edition 2024 support and the dependencies in Cargo.lock. On Linux, stty is used for terminal sizing and interactive navigation.

```sh
cargo fmt --check
cargo test --locked --offline
cargo clippy --locked --offline --all-targets -- -D warnings
cargo install --path . --locked --offline --force
```

## Usage

- `ptime`: live dashboard; Ctrl+C exits. `ptime --once` prints a single frame.
- `ptime today --json`: machine-readable dates; Iranian calendars use Tehran and Gregorian uses UTC by default.
- `ptime events 1405/09/30`, `ptime upcoming --days 90`: recorded occasions.
- `ptime search نفت --category historical --json`: search event records.
- `ptime config set language fa`: persist language. Use `auto` to restore defaults.
- `ptime tui`: experimental keyboard navigation (h/l days, j/k months, c calendar, t today, q/Ctrl+C quit).
- `ptime personal add 1405/09/30 "My event"`, `ptime personal list`, `ptime personal remove 1`.

## Data and limits

Only selected civil holidays and pre-1979 historical records are included; not a complete legal or historical calendar. Festival observance dates can vary by tradition. No Hijri lunar calendar is provided. Ancient chronology and astronomical equinox calculations remain unfinished. Personal events are stored locally in plain JSON; concurrent writes are not supported. The TUI is experimental and depends on a Unix terminal. If a forced termination leaves the terminal misconfigured, run `stty sane` and `reset`.

## Release checklist

Run all tests and Clippy on a supported Rust toolchain; verify TUI in Kitty and Alacritty, terminal resize and Ctrl+C; verify holiday data against primary sources; select a registry name and license before public distribution. No beta release is asserted by this source bundle.

## Heritage and astronomy extensions

`ptime history` lists selected Iranian history; `ptime history کوروش --lang fa` searches it. `ptime history pahlavi --json` provides year-precision records, BCE/CE and sources. Ancient records are not assigned invented month/day dates. The historic holiday dataset includes the documented October 26, 1976 holiday, not a modern holiday.

`ptime equinox 2026 --json` estimates the March equinox in UTC and Tehran time, using Meeus, *Astronomical Algorithms*, chapter 27 and the [NASA Delta T polynomial](https://eclipse.gsfc.nasa.gov/SEcat5/deltatpoly.html). Supported Gregorian years: 2005–2050. This is not an authoritative astronomical ephemeris or a change to the leap-year engine.

The catalog remains selected, not exhaustive. No lunar calendar. The terminal UI still needs manual verification; no public beta release is claimed. License and package registry identity remain owner decisions.
