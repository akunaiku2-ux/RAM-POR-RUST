//! Kalkulator IPS/IPK dan simulator *What-If* (aritmetika integer ratusan).

use std::collections::BTreeMap;

use unimal_model::{GpaCourse, GpaResult, GpaScale, GradeLetter, RetakePolicy, TargetIpsResult};

use crate::error::AcademicError;

/// Pembulatan dua desimal, setengah ke atas.
#[must_use]
pub fn round_half_up(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}

/// Pembulatan **ke atas** dua desimal (untuk tampilan IPS minimum).
#[must_use]
pub fn round_up_two(value: f64) -> f64 {
    (value * 100.0 - 1e-9).ceil() / 100.0
}

fn normalize_code(course: &GpaCourse) -> String {
    match &course.code {
        Some(code) => code.trim().to_ascii_uppercase(),
        None => course.name.trim().to_ascii_uppercase(),
    }
}

/// Menerapkan kebijakan pengulangan lalu menghitung IPS/IPK.
#[must_use]
pub fn compute(courses: &[GpaCourse], scale: &GpaScale, policy: RetakePolicy) -> GpaResult {
    let mut excluded: Vec<String> = Vec::new();
    let mut total_sks: i64 = 0;
    let mut total_sks_lulus: i64 = 0;
    let mut weighted_points: i64 = 0;
    let passing = scale.passing_weight();

    let mut selected: Vec<&GpaCourse> = Vec::new();
    match policy {
        RetakePolicy::AllAttempts => selected.extend(courses.iter()),
        other => {
            let mut grouped: BTreeMap<String, Vec<&GpaCourse>> = BTreeMap::new();
            let mut order: Vec<String> = Vec::new();
            for course in courses {
                let key = normalize_code(course);
                if !grouped.contains_key(&key) {
                    order.push(key.clone());
                }
                grouped.entry(key).or_default().push(course);
            }
            for key in order {
                let attempts = grouped.remove(&key).unwrap_or_default();
                let chosen = match other {
                    RetakePolicy::BestGrade => attempts
                        .iter()
                        .max_by_key(|course| {
                            GradeLetter::parse(&course.grade_letter)
                                .map(|grade| scale.weight(grade))
                                .unwrap_or(-1)
                        })
                        .copied(),
                    RetakePolicy::LastGrade => attempts.last().copied(),
                    _ => attempts.first().copied(),
                };
                if let Some(course) = chosen {
                    selected.push(course);
                }
            }
        }
    }

    for course in selected {
        if course.sks <= 0 {
            excluded.push(course.name.clone());
            continue;
        }
        let Some(letter) = GradeLetter::parse(&course.grade_letter) else {
            excluded.push(course.name.clone());
            continue;
        };
        let weight = scale.weight(letter);
        total_sks += course.sks;
        weighted_points += course.sks * i64::from(weight);
        if weight >= passing {
            total_sks_lulus += course.sks;
        }
    }

    let ipk = if total_sks > 0 {
        round_half_up(weighted_points as f64 / (total_sks as f64 * 100.0))
    } else {
        0.0
    };

    GpaResult {
        total_sks,
        total_sks_lulus,
        weighted_points,
        ips: ipk,
        ipk,
        scale_is_official: false,
        excluded,
    }
}

/// Menghitung IPS minimum yang diperlukan untuk mencapai target IPK.
pub fn target_ips(
    current_sks: i64,
    current_gpa: f64,
    remaining_sks: i64,
    target_gpa: f64,
) -> Result<TargetIpsResult, AcademicError> {
    if remaining_sks <= 0 {
        return Err(AcademicError::NoRemainingCredits);
    }
    if current_sks < 0 || !(0.0..=4.0).contains(&current_gpa) || !(0.0..=4.0).contains(&target_gpa)
    {
        return Err(AcademicError::InvalidInput {
            field: "gpa".to_owned(),
            reason: "di luar 0.00..=4.00".to_owned(),
        });
    }
    let current_points = current_gpa * current_sks as f64;
    let total_after = current_sks + remaining_sks;
    let required_points = target_gpa * total_after as f64 - current_points;
    let required = required_points / remaining_sks as f64;
    let max_reachable =
        round_half_up((current_points + 4.0 * remaining_sks as f64) / total_after as f64);

    if required <= 0.0 {
        return Ok(TargetIpsResult {
            target_reachable: true,
            required_ips_min: Some(0.0),
            required_ips_display: Some(0.0),
            max_reachable_gpa: max_reachable,
        });
    }
    if required > 4.0 {
        return Ok(TargetIpsResult {
            target_reachable: false,
            required_ips_min: None,
            required_ips_display: None,
            max_reachable_gpa: max_reachable,
        });
    }
    Ok(TargetIpsResult {
        target_reachable: true,
        required_ips_min: Some((required * 1_000.0).round() / 1_000.0),
        required_ips_display: Some(round_up_two(required)),
        max_reachable_gpa: max_reachable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn course(code: &str, sks: i64, grade: &str, retake: bool) -> GpaCourse {
        GpaCourse {
            name: format!("Mata Kuliah {code}"),
            code: Some(code.to_owned()),
            sks,
            grade_letter: grade.to_owned(),
            is_retake: retake,
        }
    }

    #[test]
    fn ac01_ips_vector() {
        let courses = vec![
            course("A1", 3, "A", false),
            course("A2", 3, "B+", false),
            course("A3", 2, "B", false),
            course("A4", 2, "C", false),
        ];
        let result = compute(
            &courses,
            &GpaScale::indonesia_default(),
            RetakePolicy::BestGrade,
        );
        assert_eq!(result.total_sks, 10);
        assert_eq!(result.weighted_points, 3_250);
        assert_eq!(result.ips, 3.25);
        assert_eq!(result.ipk, 3.25);
        assert!(!result.scale_is_official);
    }

    #[test]
    fn ac02_target_is_reachable() {
        let result = target_ips(80, 3.20, 64, 3.50).expect("hitung");
        assert!(result.target_reachable);
        assert!((result.required_ips_min.unwrap_or(0.0) - 3.875).abs() < 1e-9);
        assert_eq!(result.required_ips_display, Some(3.88));
    }

    #[test]
    fn ac03_target_is_impossible() {
        let result = target_ips(80, 3.20, 64, 3.75).expect("hitung");
        assert!(!result.target_reachable);
        assert_eq!(result.required_ips_min, None);
        assert_eq!(result.max_reachable_gpa, 3.56);
    }

    #[test]
    fn ac04_retake_best_grade() {
        let courses = vec![course("IF101", 3, "D", true), course("IF101", 3, "B", true)];
        let result = compute(
            &courses,
            &GpaScale::indonesia_default(),
            RetakePolicy::BestGrade,
        );
        assert_eq!(result.total_sks, 3);
        assert_eq!(result.ips, 3.00);
    }

    #[test]
    fn ac05_retake_all_attempts() {
        let courses = vec![course("IF101", 3, "D", true), course("IF101", 3, "B", true)];
        let result = compute(
            &courses,
            &GpaScale::indonesia_default(),
            RetakePolicy::AllAttempts,
        );
        assert_eq!(result.total_sks, 6);
        assert_eq!(result.weighted_points, 1_200);
        assert_eq!(result.ips, 2.00);
    }

    #[test]
    fn retake_last_grade_uses_latest_attempt() {
        let courses = vec![course("IF101", 3, "A", true), course("IF101", 3, "C", true)];
        let result = compute(
            &courses,
            &GpaScale::indonesia_default(),
            RetakePolicy::LastGrade,
        );
        assert_eq!(result.ips, 2.00);
    }

    #[test]
    fn plus_minus_scale_differs() {
        let courses = vec![course("A1", 3, "A-", false)];
        let indonesia = compute(
            &courses,
            &GpaScale::indonesia_default(),
            RetakePolicy::BestGrade,
        );
        let plus_minus = compute(
            &courses,
            &GpaScale::plus_minus_370(),
            RetakePolicy::BestGrade,
        );
        assert_eq!(indonesia.ips, 3.75);
        assert_eq!(plus_minus.ips, 3.70);
    }

    #[test]
    fn unknown_grades_are_excluded() {
        let courses = vec![course("A1", 3, "T", false), course("A2", 3, "A", false)];
        let result = compute(
            &courses,
            &GpaScale::indonesia_default(),
            RetakePolicy::BestGrade,
        );
        assert_eq!(result.total_sks, 3);
        assert_eq!(result.excluded.len(), 1);
    }

    #[test]
    fn passing_credits_respect_threshold() {
        let courses = vec![course("A1", 3, "E", false), course("A2", 2, "D", false)];
        let result = compute(
            &courses,
            &GpaScale::indonesia_default(),
            RetakePolicy::BestGrade,
        );
        assert_eq!(result.total_sks, 5);
        assert_eq!(result.total_sks_lulus, 2);
    }

    #[test]
    fn no_remaining_credits_is_an_error() {
        let err = target_ips(80, 3.2, 0, 3.5).expect_err("harus error");
        assert_eq!(err, AcademicError::NoRemainingCredits);
        assert!(target_ips(80, 4.5, 10, 3.5).is_err());
    }

    #[test]
    fn already_safe_target_returns_zero() {
        let result = target_ips(100, 3.9, 10, 3.0).expect("hitung");
        assert!(result.target_reachable);
        assert_eq!(result.required_ips_min, Some(0.0));
    }

    #[test]
    fn rounding_helpers() {
        assert_eq!(round_half_up(3.875), 3.88);
        assert_eq!(round_half_up(3.554), 3.55);
        assert_eq!(round_up_two(3.875), 3.88);
        assert_eq!(round_up_two(3.871), 3.88);
        assert_eq!(round_up_two(3.87), 3.87);
    }
}
