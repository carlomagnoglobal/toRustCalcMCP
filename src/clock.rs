//! The date in local time and the processor time used.

use num_bigint::BigInt;

use crate::number::Num;

/// The date and time at `seconds` after the start of 1970, in local time and
/// in C's form: `Fri Dec 25 15:35:49 2026`.
pub fn date(seconds: i64) -> Result<String, String> {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let seconds = local(seconds).ok_or("ctime: time out of range")?;
    let (day, second) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let (year, month, of_month) = civil(day);
    Ok(format!(
        "{} {} {of_month:2} {:02}:{:02}:{:02} {year}",
        // 1 January 1970 was a Thursday.
        DAYS[(day + 4).rem_euclid(7) as usize],
        MONTHS[month],
        second / 3600,
        second / 60 % 60,
        second % 60,
    ))
}

/// The year, the month from 0 and the day from 1, of a day after 1970 began.
fn civil(day: i64) -> (i64, usize, i64) {
    let leap = |year: i64| (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    // The calendar repeats after 400 years, which are 146097 days.
    let mut year = 1970 + 400 * day.div_euclid(146_097);
    let mut left = day.rem_euclid(146_097);
    while left >= 365 + i64::from(leap(year)) {
        left -= 365 + i64::from(leap(year));
        year += 1;
    }
    let february = 28 + i64::from(leap(year));
    let mut month = 0;
    for days in [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31] {
        if left < days {
            break;
        }
        left -= days;
        month += 1;
    }
    (year, month, left + 1)
}

/// `seconds` moved from UTC to local time.
#[cfg(unix)]
// The offset is an `i32` on 32-bit systems.
#[allow(clippy::useless_conversion)]
fn local(seconds: i64) -> Option<i64> {
    // Past this many years from now the calendar is no longer of use.
    if seconds.unsigned_abs() > 1 << 50 {
        return None;
    }
    // SAFETY: every field of `tm` may be zero, and both pointers are valid for
    // the call, which keeps neither.
    let offset = unsafe {
        let mut parts: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&(seconds as libc::time_t), &mut parts).is_null() {
            return None;
        }
        parts.tm_gmtoff
    };
    Some(seconds + i64::from(offset))
}

/// Without the system's time zone the time stays in UTC.
#[cfg(not(unix))]
fn local(seconds: i64) -> Option<i64> {
    (seconds.unsigned_abs() <= 1 << 50).then_some(seconds)
}

/// The processor time used in seconds: by the program itself, and by the
/// system for it.
#[cfg(unix)]
pub fn used() -> (Num, Num) {
    // SAFETY: every field of `rusage` may be zero, and the pointer is valid.
    let usage = unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage
    };
    let seconds = |t: libc::timeval| {
        let micros = BigInt::from(t.tv_sec) * 1_000_000 + BigInt::from(t.tv_usec);
        Num::new(micros, BigInt::from(1_000_000))
    };
    (seconds(usage.ru_utime), seconds(usage.ru_stime))
}

/// Elsewhere the time since the first call stands in for it.
#[cfg(not(unix))]
pub fn used() -> (Num, Num) {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let micros = START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_micros();
    let used = Num::new(BigInt::from(micros), BigInt::from(1_000_000));
    (used, Num::from_integer(BigInt::from(0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_of_days() {
        // From `date -u -d @SECONDS`.
        for (day, date) in [
            (0, (1970, 0, 1)),
            (-1, (1969, 11, 31)),
            (11_016, (2000, 1, 29)),
            (11_017, (2000, 2, 1)),
            (20_812, (2026, 11, 25)),
            (-25_509, (1900, 1, 28)),
            (-25_508, (1900, 2, 1)),
        ] {
            assert_eq!(civil(day), date, "{day}");
        }
    }
}
