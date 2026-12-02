use std::{
    fs::{File, OpenOptions},
    io::Write,
    path::Path,
    sync::{Mutex, OnceLock},
    time::{SystemTime, UNIX_EPOCH},
};

static LOG_FILE: OnceLock<Mutex<File>> = OnceLock::new();

fn format_timestamp(time: SystemTime) -> String {
    let elapsed = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let days_since_epoch = (elapsed.as_secs() / 86_400) as i64;
    let seconds_in_day = elapsed.as_secs() % 86_400;

    // Convert whole UTC days to a Gregorian calendar date.
    let shifted_days = days_since_epoch + 719_468;
    let era = if shifted_days >= 0 {
        shifted_days
    } else {
        shifted_days - 146_096
    } / 146_097;
    let day_of_era = shifted_days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_part + 2) / 5 + 1;
    let month = month_part + if month_part < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);

    let hour = seconds_in_day / 3_600;
    let minute = (seconds_in_day % 3_600) / 60;
    let second = seconds_in_day % 60;

    format!(
        "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}.{:03} UTC",
        elapsed.subsec_millis()
    )
}

pub fn init(path: impl AsRef<Path>) -> std::io::Result<()> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(path)?;

    LOG_FILE
        .set(Mutex::new(file))
        .map_err(|_| std::io::Error::other("Logger already initialized"))?;

    Ok(())
}

pub fn write_log(level: &str, args: std::fmt::Arguments<'_>, newline: bool) {
    // Print to terminal first.
    match level {
        "ERROR" => {
            let mut stderr = std::io::stderr().lock();
            let _ = write!(stderr, "{}", args);
            if newline {
                let _ = writeln!(stderr);
            }
        }
        _ => {
            let mut stdout = std::io::stdout().lock();
            let _ = write!(stdout, "{}", args);
            if newline {
                let _ = writeln!(stdout);
            }
        }
    }

    // Then write to the log file.
    if let Some(file) = LOG_FILE.get() {
        if let Ok(mut file) = file.lock() {
            let timestamp = format_timestamp(SystemTime::now());

            let _ = write!(file, "[{}] [{}] ", timestamp, level);
            let _ = file.write_fmt(args);

            if newline {
                let _ = writeln!(file);
            }

            let _ = file.flush();
        }
    }
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::logging::write_log("INFO", format_args!(""), true)
    };
    ($($arg:tt)*) => {
        $crate::logging::write_log("INFO", format_args!($($arg)*), true)
    };
}

#[macro_export]
macro_rules! eprintln {
    () => {
        $crate::logging::write_log("ERROR", format_args!(""), true)
    };
    ($($arg:tt)*) => {
        $crate::logging::write_log("ERROR", format_args!($($arg)*), true)
    };
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        $crate::logging::write_log("INFO", format_args!($($arg)*), false)
    };
}

#[macro_export]
macro_rules! eprint {
    ($($arg:tt)*) => {
        $crate::logging::write_log("ERROR", format_args!($($arg)*), false)
    };
}

#[cfg(test)]
mod tests {
    use super::format_timestamp;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn formats_utc_timestamps_readably() {
        assert_eq!(format_timestamp(UNIX_EPOCH), "1970-01-01 00:00:00.000 UTC");

        assert_eq!(
            format_timestamp(UNIX_EPOCH + Duration::from_secs(1_709_210_096)),
            "2024-02-29 12:34:56.000 UTC"
        );
    }
}
