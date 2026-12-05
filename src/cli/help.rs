pub fn print_help() {
    println!(
        r#"PTime
Persian Time, History & Civilization

USAGE
    ptime [COMMAND] [OPTIONS]

COMMANDS
    personal list             List local personal events
    personal add DATE TITLE   Save a local event
    personal remove ID        Remove a local event
    tui                       Interactive calendar navigation
    today                     Show live calendar dashboard
    month [YEAR MONTH]        Show a monthly calendar
    year [YEAR]               Show a yearly calendar
    info DATE                 Show date information
    weekday DATE              Show the weekday
    convert DATE              Convert between calendars
    add DATE                  Add days, weeks, months or years
    subtract DATE             Subtract date units
    events [DATE]             Show recorded events and holidays
    history [QUERY]           Browse selected Iranian historical chronology
    equinox YEAR              Estimate March equinox (Gregorian 2005–2050)
    search QUERY              Search events (--category NAME)
    upcoming                  Show upcoming events (--days N)
    diff DATE DATE            Calculate signed day difference

CONFIGURATION
    config show               Show saved configuration
    config path               Show configuration file path
    config set calendar NAME  Save default calendar
    config set language LANG  Save en, fa or auto
    config set digits TYPE    Save latin, persian or auto
    config set week-start DAY Save monday, saturday, sunday or auto
    config set theme NAME     Save royal, dracula or auto
    config set layout NAME    Save royal, compact or auto
    config set watch N        Save refresh seconds (1..3600) or auto
    config set show-events BOOL   true, false or auto
    config set show-progress BOOL true, false or auto
    config set show-clock BOOL    true, false or auto
    config reset              Restore factory defaults

OPTIONS
    -c, --calendar NAME       solar, imperial, gregorian
    --from NAME               Source calendar for conversion
    --to NAME                 Target calendar for conversion
    --lang LANG               en, fa
    --digits TYPE             latin, persian
    --week-start DAY          saturday, monday, sunday
    --days N                  Number of days
    --weeks N                 Number of weeks
    --months N                Number of months
    --years N                 Number of years
    --layout NAME             royal or compact (dashboard)
    --watch N                 Refresh every 1..3600 seconds
    --date-only               Print date and exit
    --time-only               Show clock (live on terminal)
    --no-events               Hide dashboard events
    --no-progress             Hide annual progress
    --no-clock                Hide dashboard clocks
    --once                    Display once and exit
    --format NAME             text, json, jsonl, csv, yaml, toml, xml, ics
                              ICS: events/upcoming only; other exports: JSON-capable commands
    --json                    Machine-readable output
    --utc                     Use UTC for today's date
    --theme NAME              royal, dracula (visual commands)
    --no-color                Disable terminal colors
    -h, --help                Show this help
    -V, --version             Show version

LIVE DASHBOARD
    Refreshes every second.
    Press Ctrl+C to exit.

EXAMPLES
    ptime
    ptime --calendar imperial
    ptime month 1405 9 --lang fa
    ptime year 2026 --calendar gregorian
    ptime convert 2026/12/04 --from gregorian --to solar
    ptime add 1405/09/13 --days 30
    ptime today --json

DEFAULT CALENDAR
    Solar Hijri (unless changed by saved configuration)

Persian Calendar & History
Inside Your Terminal."#
    );
}
