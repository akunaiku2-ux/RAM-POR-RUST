//! Utilitas waktu tanpa dependensi: epoch milidetik UTC ⇄ ISO-8601.

const MS_PER_DAY: i64 = 86_400_000;

/// Algoritma `civil_from_days` (Howard Hinnant) untuk (y, m, d) dari hari epoch.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + u64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

/// Format `YYYY-MM-DDThh:mm:ssZ` dari epoch milidetik UTC.
#[must_use]
pub fn format_iso8601_utc(epoch_ms: i64) -> String {
    let days = epoch_ms.div_euclid(MS_PER_DAY);
    let mut remainder = epoch_ms.rem_euclid(MS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    let hour = remainder / 3_600_000;
    remainder %= 3_600_000;
    let minute = remainder / 60_000;
    let second = (remainder % 60_000) / 1_000;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Format `YYYY-MM-DD` dari epoch milidetik UTC.
#[must_use]
pub fn format_date_utc(epoch_ms: i64) -> String {
    let days = epoch_ms.div_euclid(MS_PER_DAY);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Urai `YYYY-MM-DDThh:mm:ssZ` (atau `YYYY-MM-DD`) menjadi epoch milidetik.
#[must_use]
pub fn parse_iso8601_utc(text: &str) -> Option<i64> {
    let trimmed = text.trim();
    let (date_part, time_part) = match trimmed.split_once('T') {
        Some((date, time)) => (date, Some(time.trim_end_matches('Z'))),
        None => (trimmed.trim_end_matches('Z'), None),
    };
    let mut date_iter = date_part.split('-');
    let year: i64 = date_iter.next()?.parse().ok()?;
    let month: u32 = date_iter.next()?.parse().ok()?;
    let day: u32 = date_iter.next()?.parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut millis = days_from_civil(year, month, day) * MS_PER_DAY;
    if let Some(time) = time_part {
        let mut time_iter = time.split(':');
        let hour: i64 = time_iter.next()?.parse().ok()?;
        let minute: i64 = time_iter.next().unwrap_or("0").parse().ok()?;
        let second: i64 = time_iter.next().unwrap_or("0").parse().ok()?;
        if !(0..=23).contains(&hour) || !(0..=59).contains(&minute) || !(0..=60).contains(&second) {
            return None;
        }
        millis += hour * 3_600_000 + minute * 60_000 + second * 1_000;
    }
    Some(millis)
}

/// `true` bila waktu ISO `candidate` masih berlaku minimal `margin_ms` lagi.
#[must_use]
pub fn iso_is_future(candidate: &str, now_ms: i64, margin_ms: i64) -> bool {
    match parse_iso8601_utc(candidate) {
        Some(value) => value > now_ms + margin_ms,
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_formats_correctly() {
        assert_eq!(format_iso8601_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(
            format_iso8601_utc(1_700_000_000_000),
            "2023-11-14T22:13:20Z"
        );
        assert_eq!(format_date_utc(1_700_000_000_000), "2023-11-14");
    }

    #[test]
    fn parsing_round_trips() {
        for raw in [
            "1970-01-01T00:00:00Z",
            "2025-05-05T05:05:05Z",
            "2026-12-25T00:00:00Z",
        ] {
            let ms = parse_iso8601_utc(raw).expect("parse");
            assert_eq!(format_iso8601_utc(ms), raw);
        }
        assert_eq!(parse_iso8601_utc("2025-05-05"), Some(1_746_403_200_000));
    }

    #[test]
    fn invalid_values_return_none() {
        for raw in ["", "kemarin", "2025-13-01T00:00:00Z", "2025-01-32"] {
            assert_eq!(parse_iso8601_utc(raw), None);
        }
    }

    #[test]
    fn future_check_uses_margin() {
        let now = parse_iso8601_utc("2026-01-01T00:00:00Z").expect("now");
        assert!(iso_is_future("2026-01-02T00:00:00Z", now, 60_000));
        assert!(!iso_is_future("2026-01-01T00:00:30Z", now, 60_000));
        assert!(!iso_is_future("bukan tanggal", now, 0));
    }
}
