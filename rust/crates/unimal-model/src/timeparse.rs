//! Penguraian waktu kuliah murni (tanpa jam sistem).

/// Mengurai `08:00`, `08.00`, `8:0` menjadi menit sejak tengah malam.
#[must_use]
pub fn parse_clock_minutes(raw: &str) -> Option<i32> {
    let cleaned = raw.trim().trim_end_matches(|c: char| c.is_alphabetic());
    let normalized = cleaned.replace('.', ":").replace(' ', "");
    let (hour, minute) = normalized.split_once(':')?;
    let hour: i32 = hour.trim().parse().ok()?;
    let minute_digits: String = minute
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let minute: i32 = if minute_digits.is_empty() {
        0
    } else {
        minute_digits.parse().ok()?
    };
    if !(0..=24).contains(&hour) || !(0..=59).contains(&minute) {
        return None;
    }
    Some(hour * 60 + minute)
}

/// Mengurai rentang `08:00 - 09:40` menjadi `(mulai, selesai)` dalam menit.
#[must_use]
pub fn parse_time_range(raw: &str) -> Option<(i32, i32)> {
    let normalized = raw.replace(['–', '—'], "-");
    let mut parts = normalized.split('-');
    let start = parse_clock_minutes(parts.next()?)?;
    let end = parse_clock_minutes(parts.next()?)?;
    if end <= start {
        return None;
    }
    Some((start, end))
}

/// Format menit menjadi `HH:MM`.
#[must_use]
pub fn format_clock_minutes(minutes: i32) -> String {
    let clamped = minutes.clamp(0, 24 * 60);
    format!("{:02}:{:02}", clamped / 60, clamped % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_variants_are_parsed() {
        assert_eq!(parse_clock_minutes("08:00"), Some(480));
        assert_eq!(parse_clock_minutes("8.00"), Some(480));
        assert_eq!(parse_clock_minutes(" 13:40 "), Some(820));
        assert_eq!(parse_clock_minutes("24:00"), Some(1440));
        assert_eq!(parse_clock_minutes("25:00"), None);
        assert_eq!(parse_clock_minutes("jam"), None);
    }

    #[test]
    fn ranges_require_positive_duration() {
        assert_eq!(parse_time_range("08:00 - 09:40"), Some((480, 580)));
        assert_eq!(parse_time_range("08.00-09.40"), Some((480, 580)));
        assert_eq!(parse_time_range("09:40 - 09:40"), None);
        assert_eq!(parse_time_range("tanpa jam"), None);
    }

    #[test]
    fn formatting_is_zero_padded() {
        assert_eq!(format_clock_minutes(480), "08:00");
        assert_eq!(format_clock_minutes(0), "00:00");
        assert_eq!(format_clock_minutes(-5), "00:00");
    }
}
