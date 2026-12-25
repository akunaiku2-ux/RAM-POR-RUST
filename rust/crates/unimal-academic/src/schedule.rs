//! Deteksi bentrok jadwal, kelas berikutnya (WIB), dan rencana pengingat.

use unimal_model::{NextClass, ReminderPlan, ScheduleConflict, ScheduleDay, ScheduleEntry};

/// Offset WIB tetap (UTC+7, tanpa DST).
pub const WIB_OFFSET_MS: i64 = 7 * 60 * 60 * 1_000;
/// Satu hari dalam milidetik.
pub const DAY_MS: i64 = 24 * 60 * 60 * 1_000;

/// Indeks hari (Senin = 0 ... Minggu = 6) untuk epoch milidetik WIB.
#[must_use]
pub fn wib_weekday_index(wib_ms: i64) -> i64 {
    // 1970-01-01 adalah Kamis (indeks 3 bila Senin = 0).
    (wib_ms.div_euclid(DAY_MS) + 3).rem_euclid(7)
}

/// Menit sejak tengah malam WIB.
#[must_use]
pub fn wib_minute_of_day(wib_ms: i64) -> i32 {
    ((wib_ms.rem_euclid(DAY_MS)) / 60_000) as i32
}

/// Indeks hari untuk [`ScheduleDay`].
#[must_use]
pub fn day_index(day: ScheduleDay) -> i64 {
    match day {
        ScheduleDay::Senin => 0,
        ScheduleDay::Selasa => 1,
        ScheduleDay::Rabu => 2,
        ScheduleDay::Kamis => 3,
        ScheduleDay::Jumat => 4,
        ScheduleDay::Sabtu => 5,
        ScheduleDay::Minggu => 6,
    }
}

fn same_entry(a: &ScheduleEntry, b: &ScheduleEntry) -> bool {
    a.day == b.day
        && a.start_minute == b.start_minute
        && a.end_minute == b.end_minute
        && a.course_name == b.course_name
        && a.room == b.room
}

/// Menggabungkan entri identik yang tercatat ganda.
#[must_use]
pub fn dedupe(entries: &[ScheduleEntry]) -> Vec<ScheduleEntry> {
    let mut out: Vec<ScheduleEntry> = Vec::new();
    for entry in entries {
        if !out.iter().any(|existing| same_entry(existing, entry)) {
            out.push(entry.clone());
        }
    }
    out
}

/// Mendeteksi bentrok jadwal pada hari yang sama.
#[must_use]
pub fn detect_conflicts(entries: &[ScheduleEntry]) -> Vec<ScheduleConflict> {
    let unique = dedupe(entries);
    let mut conflicts = Vec::new();
    for (index, first) in unique.iter().enumerate() {
        for second in unique.iter().skip(index + 1) {
            if first.day != second.day {
                continue;
            }
            if first.start_minute < second.end_minute && second.start_minute < first.end_minute {
                conflicts.push(ScheduleConflict {
                    day: first.day,
                    first_course: first.course_name.clone(),
                    second_course: second.course_name.clone(),
                });
            }
        }
    }
    conflicts
}

/// Kelas berikutnya dalam 7 hari ke depan, memakai WIB tetap.
#[must_use]
pub fn next_class(entries: &[ScheduleEntry], now_utc_ms: i64) -> NextClass {
    let wib_now = now_utc_ms + WIB_OFFSET_MS;
    let today = wib_weekday_index(wib_now);
    let now_minute = wib_minute_of_day(wib_now);
    let unique = dedupe(entries);

    let ongoing = unique
        .iter()
        .find(|entry| {
            day_index(entry.day) == today
                && entry.start_minute <= now_minute
                && now_minute < entry.end_minute
        })
        .cloned();

    let mut next: Option<(i64, &ScheduleEntry)> = None;
    for entry in &unique {
        let offset = (day_index(entry.day) - today).rem_euclid(7);
        let mut day_offset = offset;
        if offset == 0 && entry.start_minute <= now_minute {
            day_offset = 7;
        }
        if day_offset > 7 {
            continue;
        }
        let candidate_key = day_offset * 1_440 + i64::from(entry.start_minute);
        match &next {
            Some((best_key, _)) if *best_key <= candidate_key => {}
            _ => next = Some((candidate_key, entry)),
        }
    }

    let (day_offset, entry) = match next {
        Some((key, entry)) => (key / 1_440, Some(entry.clone())),
        None => (0, None),
    };
    let fire_at = entry.as_ref().map(|entry| {
        let day_start = wib_now.div_euclid(DAY_MS) * DAY_MS + day_offset * DAY_MS;
        day_start + i64::from(entry.start_minute) * 60_000 - WIB_OFFSET_MS
    });

    NextClass {
        ongoing,
        next: entry,
        fire_at_utc_ms: fire_at,
    }
}

/// Rencana pengingat untuk 7 hari ke depan.
#[must_use]
pub fn plan_reminders(
    entries: &[ScheduleEntry],
    now_utc_ms: i64,
    minutes_before: u32,
) -> Vec<ReminderPlan> {
    let wib_now = now_utc_ms + WIB_OFFSET_MS;
    let today = wib_weekday_index(wib_now);
    let day_start_today = wib_now.div_euclid(DAY_MS) * DAY_MS;
    let mut out = Vec::new();
    for entry in dedupe(entries) {
        for day_offset in 0..7_i64 {
            if (today + day_offset).rem_euclid(7) != day_index(entry.day) {
                continue;
            }
            let start_wib =
                day_start_today + day_offset * DAY_MS + i64::from(entry.start_minute) * 60_000;
            let fire_wib = start_wib - i64::from(minutes_before) * 60_000;
            if fire_wib <= wib_now {
                continue;
            }
            out.push(ReminderPlan {
                fire_at_utc_ms: fire_wib - WIB_OFFSET_MS,
                class: entry.clone(),
            });
        }
    }
    out.sort_by_key(|plan| plan.fire_at_utc_ms);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use unimal_model::timefmt;

    fn entry(day: ScheduleDay, start: i32, end: i32, name: &str) -> ScheduleEntry {
        ScheduleEntry {
            day,
            start_minute: start,
            end_minute: end,
            course_name: name.to_owned(),
            room: None,
            lecturer: None,
        }
    }

    #[test]
    fn ac06_adjacent_classes_do_not_conflict() {
        let entries = vec![
            entry(ScheduleDay::Senin, 480, 580, "Matematika"),
            entry(ScheduleDay::Senin, 580, 680, "Fisika"),
        ];
        assert!(detect_conflicts(&entries).is_empty());
    }

    #[test]
    fn overlapping_classes_conflict() {
        let entries = vec![
            entry(ScheduleDay::Senin, 480, 580, "Matematika"),
            entry(ScheduleDay::Senin, 540, 640, "Fisika"),
            entry(ScheduleDay::Selasa, 480, 580, "Kimia"),
        ];
        let conflicts = detect_conflicts(&entries);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].first_course, "Matematika");
    }

    #[test]
    fn duplicates_are_merged_not_conflicting() {
        let entries = vec![
            entry(ScheduleDay::Senin, 480, 580, "Matematika"),
            entry(ScheduleDay::Senin, 480, 580, "Matematika"),
        ];
        assert!(detect_conflicts(&entries).is_empty());
        assert_eq!(dedupe(&entries).len(), 1);
    }

    #[test]
    fn ac07_friday_night_finds_monday_class() {
        // Jumat 2026-01-02 20:00 WIB = 13:00 UTC.
        let now = timefmt::parse_iso8601_utc("2026-01-02T13:00:00Z").expect("now");
        let entries = vec![entry(ScheduleDay::Senin, 480, 580, "Matematika")];
        let next = next_class(&entries, now);
        let class = next.next.expect("kelas Senin");
        assert_eq!(class.course_name, "Matematika");
        let fire = next.fire_at_utc_ms.expect("waktu");
        // Senin 2026-01-05 08:00 WIB = 01:00 UTC.
        assert_eq!(
            fire,
            timefmt::parse_iso8601_utc("2026-01-05T01:00:00Z").expect("target")
        );
    }

    #[test]
    fn ongoing_class_is_reported_separately() {
        // Senin 2026-01-05 08:30 WIB = 01:30 UTC.
        let now = timefmt::parse_iso8601_utc("2026-01-05T01:30:00Z").expect("now");
        let entries = vec![
            entry(ScheduleDay::Senin, 480, 580, "Matematika"),
            entry(ScheduleDay::Selasa, 480, 580, "Fisika"),
        ];
        let next = next_class(&entries, now);
        assert_eq!(
            next.ongoing.as_ref().map(|e| e.course_name.as_str()),
            Some("Matematika")
        );
        assert_eq!(
            next.next.as_ref().map(|e| e.course_name.as_str()),
            Some("Fisika")
        );
    }

    #[test]
    fn reminders_are_sorted_and_respect_lead_time() {
        let now = timefmt::parse_iso8601_utc("2026-01-05T00:00:00Z").expect("now");
        let entries = vec![
            entry(ScheduleDay::Senin, 480, 580, "Matematika"),
            entry(ScheduleDay::Rabu, 600, 700, "Fisika"),
        ];
        let plans = plan_reminders(&entries, now, 15);
        assert_eq!(plans.len(), 2);
        assert!(plans[0].fire_at_utc_ms < plans[1].fire_at_utc_ms);
        assert_eq!(
            plans[0].fire_at_utc_ms,
            timefmt::parse_iso8601_utc("2026-01-05T00:45:00Z").expect("target")
        );
    }

    #[test]
    fn empty_schedule_is_safe() {
        let next = next_class(&[], 0);
        assert!(next.next.is_none());
        assert!(next.ongoing.is_none());
        assert!(plan_reminders(&[], 0, 15).is_empty());
    }

    #[test]
    fn wib_helpers_are_consistent() {
        let monday_8 = timefmt::parse_iso8601_utc("2026-01-05T01:00:00Z").expect("ts");
        assert_eq!(wib_weekday_index(monday_8 + WIB_OFFSET_MS), 0);
        assert_eq!(wib_minute_of_day(monday_8 + WIB_OFFSET_MS), 480);
    }
}
