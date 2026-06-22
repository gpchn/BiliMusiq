use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::OnceLock;

static LOGGER: OnceLock<Mutex<std::fs::File>> = OnceLock::new();

struct FileLogger;

fn log_path() -> PathBuf {
    let exe_dir = std::env::current_exe()
        .expect("failed to get executable path")
        .parent()
        .expect("failed to get executable directory")
        .to_path_buf();
    exe_dir.join("bilimusiq.log")
}

/// Initialise the file logger. Must be called once at startup.
pub fn init() {
    let path = log_path();
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .unwrap_or_else(|e| panic!("failed to open log file {:?}: {}", path, e));

    // Rotate if too large (>5 MB) before starting fresh
    if file.metadata().map(|m| m.len()).unwrap_or(0) > 5 * 1024 * 1024 {
        drop(file);
        let rotated = path.with_extension("log.old");
        let _ = std::fs::rename(&path, &rotated);
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .unwrap_or_else(|e| panic!("failed to reopen log file: {}", e));
        LOGGER.set(Mutex::new(file)).ok();
    } else {
        LOGGER.set(Mutex::new(file)).ok();
    }

    log::set_logger(&FileLogger).expect("failed to set logger");
    log::set_max_level(log::LevelFilter::Info);
    log::info!("=== BiliMusiq started ===");
}

fn format_timestamp() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    // Break down total seconds into date/time components
    let days = now / 86400;
    let time_secs = now % 86400;
    let h = time_secs / 3600;
    let m = (time_secs % 3600) / 60;
    let s = time_secs % 60;

    // Days since 1970-01-01 → year/month/day
    let mut y = 1970i64;
    let mut remaining = days as i64;
    loop {
        let days_in_year = if is_leap(y) { 366 } else { 365 };
        if remaining < days_in_year {
            break;
        }
        remaining -= days_in_year;
        y += 1;
    }
    let month_days = if is_leap(y) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };
    let mut mon = 1u32;
    let mut day = remaining as u32 + 1;
    for &md in &month_days {
        if day <= md {
            break;
        }
        day -= md;
        mon += 1;
    }

    format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mon, day, h, m, s)
}

fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

impl log::Log for FileLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }

    fn log(&self, record: &log::Record) {
        if let Some(file) = LOGGER.get() {
            if let Ok(mut guard) = file.lock() {
                let ts = format_timestamp();
                let _ = writeln!(
                    guard,
                    "[{}] [{:5}] {}",
                    ts,
                    record.level(),
                    record.args(),
                );
            }
        }
    }

    fn flush(&self) {
        if let Some(file) = LOGGER.get() {
            if let Ok(mut guard) = file.lock() {
                guard.flush().ok();
            }
        }
    }
}
