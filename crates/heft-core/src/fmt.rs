//! Number and date formatting shared by the UI and exports. PUBLIC CONTRACT.

#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub enum Unit {
    /// Pick B / KB / MB / GB / TB per value.
    #[default]
    Auto,
    KB,
    MB,
    GB,
}

/// Binary units (1 KB = 1024 B), one decimal: "50.5 GB", "622.7 MB", "0 B".
pub fn format_size(bytes: u64, unit: Unit) -> String {
    const NAMES: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let idx = match unit {
        Unit::KB => 1,
        Unit::MB => 2,
        Unit::GB => 3,
        Unit::Auto => {
            let mut i = 0;
            let mut v = bytes;
            while v >= 1024 && i < NAMES.len() - 1 {
                v /= 1024;
                i += 1;
            }
            i
        }
    };
    if idx == 0 {
        return format!("{bytes} B");
    }
    let value = bytes as f64 / 1024f64.powi(idx as i32);
    format!("{value:.1} {}", NAMES[idx])
}

/// Thousands separated by a thin space: "682 904".
pub fn format_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

/// Share of `part` in `whole` with one decimal: "75.8 %"; "0.0 %" when whole is 0.
pub fn format_percent(part: u64, whole: u64) -> String {
    let pct = if whole == 0 { 0.0 } else { part as f64 * 100.0 / whole as f64 };
    format!("{pct:.1} %")
}

/// Local-time date "YYYY-MM-DD" from Unix seconds; empty string for 0.
pub fn format_date(unix_secs: i64) -> String {
    if unix_secs <= 0 {
        return String::new();
    }
    match local_ymd(unix_secs) {
        Some((y, m, d, ..)) => format!("{y:04}-{m:02}-{d:02}"),
        None => format_date_utc(unix_secs),
    }
}

/// Local-time "YYYY-MM-DD HH:MM" from Unix seconds; empty string for 0.
pub fn format_datetime(unix_secs: i64) -> String {
    match local_ymd(unix_secs).filter(|_| unix_secs > 0) {
        Some((y, m, d, h, mi)) => format!("{y:04}-{m:02}-{d:02} {h:02}:{mi:02}"),
        None => format_date(unix_secs),
    }
}

#[cfg(windows)]
pub fn local_ymd(unix_secs: i64) -> Option<(i64, u32, u32, u32, u32)> {
    use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows_sys::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    let t = (unix_secs + 11_644_473_600) as u64 * 10_000_000;
    let ft = FILETIME { dwLowDateTime: t as u32, dwHighDateTime: (t >> 32) as u32 };
    let mut utc: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    unsafe {
        if FileTimeToSystemTime(&ft, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0
        {
            return None;
        }
    }
    Some((local.wYear as i64, local.wMonth as u32, local.wDay as u32, local.wHour as u32, local.wMinute as u32))
}

#[cfg(unix)]
pub fn local_ymd(unix_secs: i64) -> Option<(i64, u32, u32, u32, u32)> {
    let t = unix_secs as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() {
        return None;
    }
    Some((tm.tm_year as i64 + 1900, tm.tm_mon as u32 + 1, tm.tm_mday as u32, tm.tm_hour as u32, tm.tm_min as u32))
}

#[cfg(not(any(windows, unix)))]
pub fn local_ymd(_unix_secs: i64) -> Option<(i64, u32, u32, u32, u32)> {
    None
}

/// UTC date "YYYY-MM-DD" from Unix seconds.
pub fn format_date_utc(unix_secs: i64) -> String {
    let days = unix_secs.div_euclid(86_400);
    // Civil-from-days (Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + (m <= 2) as i64;
    format!("{y:04}-{m:02}-{d:02}")
}
