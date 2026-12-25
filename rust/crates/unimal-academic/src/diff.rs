//! Diff nilai KHS: snapshot pertama menjadi garis dasar.

use unimal_model::KhsCourse;

/// Satu semester pada snapshot KHS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemesterKhs {
    pub label: String,
    pub courses: Vec<KhsCourse>,
}

/// Perubahan nilai yang terdeteksi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GradeChange {
    pub semester_label: String,
    pub course_code: String,
    pub course_name: String,
    pub old_grade: Option<String>,
    pub new_grade: String,
}

/// Membandingkan snapshot (`None` = belum ada baseline → 0 event).
#[must_use]
pub fn diff_snapshots(
    previous: Option<&[SemesterKhs]>,
    current: &[SemesterKhs],
) -> Vec<GradeChange> {
    let Some(previous) = previous else {
        return Vec::new();
    };
    let mut changes = Vec::new();
    for semester in current {
        let baseline = previous
            .iter()
            .find(|candidate| candidate.label == semester.label);
        for course in &semester.courses {
            let old = baseline.and_then(|baseline| {
                baseline
                    .courses
                    .iter()
                    .find(|candidate| candidate.code == course.code)
                    .map(|candidate| candidate.grade_letter.clone())
            });
            match old {
                None => changes.push(GradeChange {
                    semester_label: semester.label.clone(),
                    course_code: course.code.clone(),
                    course_name: course.name.clone(),
                    old_grade: None,
                    new_grade: course.grade_letter.clone(),
                }),
                Some(previous_grade) if previous_grade != course.grade_letter => {
                    changes.push(GradeChange {
                        semester_label: semester.label.clone(),
                        course_code: course.code.clone(),
                        course_name: course.name.clone(),
                        old_grade: Some(previous_grade),
                        new_grade: course.grade_letter.clone(),
                    });
                }
                Some(_) => {}
            }
        }
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn course(code: &str, grade: &str) -> KhsCourse {
        KhsCourse {
            code: code.to_owned(),
            name: format!("Mata Kuliah {code}"),
            sks: 3,
            grade_letter: grade.to_owned(),
            recognized_grade: true,
        }
    }

    fn semester(label: &str, courses: Vec<KhsCourse>) -> SemesterKhs {
        SemesterKhs {
            label: label.to_owned(),
            courses,
        }
    }

    #[test]
    fn ac08_first_snapshot_has_no_events() {
        let current = vec![semester("2025/2026 Ganjil", vec![course("IF101", "A")])];
        assert!(diff_snapshots(None, &current).is_empty());
    }

    #[test]
    fn ac09_grade_change_produces_one_event() {
        let previous = vec![semester("2025/2026 Ganjil", vec![course("IF101", "C")])];
        let current = vec![semester("2025/2026 Ganjil", vec![course("IF101", "B")])];
        let changes = diff_snapshots(Some(&previous), &current);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].old_grade.as_deref(), Some("C"));
        assert_eq!(changes[0].new_grade, "B");
    }

    #[test]
    fn unchanged_grades_produce_nothing() {
        let previous = vec![semester("2025/2026 Ganjil", vec![course("IF101", "B")])];
        let current = vec![semester("2025/2026 Ganjil", vec![course("IF101", "B")])];
        assert!(diff_snapshots(Some(&previous), &current).is_empty());
    }

    #[test]
    fn new_course_produces_event_with_null_old_grade() {
        let previous = vec![semester("2025/2026 Ganjil", vec![course("IF101", "A")])];
        let current = vec![semester(
            "2025/2026 Ganjil",
            vec![course("IF101", "A"), course("IF102", "B")],
        )];
        let changes = diff_snapshots(Some(&previous), &current);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].old_grade, None);
        assert_eq!(changes[0].course_code, "IF102");
    }

    #[test]
    fn removed_course_produces_nothing() {
        let previous = vec![semester(
            "2025/2026 Ganjil",
            vec![course("IF101", "A"), course("IF102", "B")],
        )];
        let current = vec![semester("2025/2026 Ganjil", vec![course("IF101", "A")])];
        assert!(diff_snapshots(Some(&previous), &current).is_empty());
    }

    #[test]
    fn new_semester_is_treated_as_baseline_row() {
        let previous = vec![semester("2025/2026 Ganjil", vec![course("IF101", "A")])];
        let current = vec![
            semester("2025/2026 Ganjil", vec![course("IF101", "A")]),
            semester("2025/2026 Genap", vec![course("IF201", "B")]),
        ];
        let changes = diff_snapshots(Some(&previous), &current);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].semester_label, "2025/2026 Genap");
    }
}
