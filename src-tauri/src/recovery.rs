//! What the app does when the engine of its window stops, and the log that says why it happened.
//!
//! The log lives in the app's log folder (`%LOCALAPPDATA%\io.github.spongedios.chispa\logs\chispa.log`). It holds no
//! token and no chat text: only when the app started, what stopped, what the app did, and why a chat ended.

use crate::platform::{Stopped, ViewStopped};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// The log grows to this size, then the old half moves to `chispa.old.log`.
const LOG_LIMIT: u64 = 512 * 1024;
/// At most this many new starts inside `RESTART_WINDOW`, so a broken engine cannot make the app start forever.
const RESTARTS_ALLOWED: usize = 3;
const RESTART_WINDOW: u64 = 10 * 60;

/// What the app does about a stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remedy {
    /// Load the page again.
    Reload,
    /// Start the app again: the session and the channel come back by themselves.
    Restart,
    /// Nothing: the engine replaces the process itself, or the app already started again too often.
    Wait,
}

/// The remedy for `stopped`, given the seconds (since 1970) of the recent new starts.
pub fn remedy(stopped: Stopped, restarts: &[u64], now: u64) -> Remedy {
    match stopped {
        Stopped::Page => Remedy::Reload,
        Stopped::Engine => {
            let recent = restarts.iter().filter(|&&at| now.saturating_sub(at) < RESTART_WINDOW).count();
            if recent < RESTARTS_ALLOWED { Remedy::Restart } else { Remedy::Wait }
        }
        Stopped::Graphics | Stopped::Helper => Remedy::Wait,
    }
}

/// Seconds since 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

/// The app's log, and the record of its recent new starts. Writing never fails loudly: a log that cannot be written
/// must not stop the app.
pub struct Log {
    dir: PathBuf,
}

impl Log {
    pub fn new(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self { dir }
    }

    /// Adds one line, with the time in UTC.
    pub fn record(&self, line: &str) {
        let path = self.dir.join("chispa.log");
        if fs::metadata(&path).is_ok_and(|meta| meta.len() > LOG_LIMIT) {
            let _ = fs::rename(&path, self.dir.join("chispa.old.log"));
        }
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(file, "{}  {}", stamp(now()), line.replace(['\r', '\n'], " "));
        }
    }

    /// The seconds of the recent new starts after a stop.
    pub fn restarts(&self) -> Vec<u64> {
        fs::read_to_string(self.dir.join("restarts")).unwrap_or_default().lines().filter_map(|line| line.trim().parse().ok()).collect()
    }

    /// Notes a new start, keeping the last few.
    pub fn note_restart(&self, at: u64) {
        let mut restarts = self.restarts();
        restarts.push(at);
        let keep = restarts.split_off(restarts.len().saturating_sub(10));
        let text: String = keep.iter().map(|at| format!("{at}\n")).collect();
        let _ = fs::write(self.dir.join("restarts"), text);
    }
}

/// The line of the log for a stop and its remedy.
pub fn describe(stop: &ViewStopped, remedy: Remedy) -> String {
    let action = match remedy {
        Remedy::Reload => "reloading the page",
        Remedy::Restart => "starting the app again",
        Remedy::Wait => "waiting",
    };
    format!("view stopped: {}; {action}", stop.detail)
}

/// `YYYY-MM-DD HH:MM:SSZ` for seconds since 1970, without a date library.
fn stamp(seconds: u64) -> String {
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    // Howard Hinnant's days-to-civil algorithm.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_reloads_and_the_engine_starts_again() {
        assert_eq!(remedy(Stopped::Page, &[], 1_000), Remedy::Reload);
        assert_eq!(remedy(Stopped::Engine, &[], 1_000), Remedy::Restart);
        assert_eq!(remedy(Stopped::Graphics, &[], 1_000), Remedy::Wait);
        assert_eq!(remedy(Stopped::Helper, &[], 1_000), Remedy::Wait);
    }

    #[test]
    fn the_app_stops_starting_again_after_three_quick_tries() {
        let now = 100_000;
        assert_eq!(remedy(Stopped::Engine, &[now - 30, now - 20], now), Remedy::Restart);
        assert_eq!(remedy(Stopped::Engine, &[now - 30, now - 20, now - 10], now), Remedy::Wait);
        // Old starts no longer count.
        assert_eq!(remedy(Stopped::Engine, &[now - 3_000, now - 2_000, now - 10], now), Remedy::Restart);
    }

    #[test]
    fn times_read_as_calendar_dates() {
        assert_eq!(stamp(0), "1970-01-01 00:00:00Z");
        assert_eq!(stamp(951_782_400), "2000-02-29 00:00:00Z");
        assert_eq!(stamp(1_797_712_207), "2026-12-19 20:30:07Z");
    }

    #[test]
    fn the_log_keeps_lines_and_the_last_starts() {
        let dir = std::env::temp_dir().join(format!("chispa-log-test-{}", std::process::id()));
        let log = Log::new(dir.clone());
        log.record("start\nwith a break");
        for at in 1..=12 {
            log.note_restart(at);
        }
        let text = fs::read_to_string(dir.join("chispa.log")).unwrap();
        assert!(text.ends_with("  start with a break\n"));
        assert_eq!(log.restarts(), (3..=12).collect::<Vec<u64>>());
        let _ = fs::remove_dir_all(dir);
    }
}
