use std::io::{self, Write};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn run<F>(mut render: F, refresh: u64) -> Result<(), String>
where
    F: FnMut() -> Result<(), String>,
{
    loop {
        render()?;

        io::stdout().flush().map_err(|error| error.to_string())?;

        let elapsed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?;

        let nanos = u64::from(elapsed.subsec_nanos());

        let delay = Duration::from_secs(refresh) - Duration::from_nanos(nanos);

        thread::sleep(delay);
    }
}
