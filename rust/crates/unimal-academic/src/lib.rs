//! `unimal-academic` — logika murni: tanpa I/O, tanpa jaringan, waktu diinjeksikan.
#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented
)]
#![cfg_attr(
    test,
    allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod diff;
pub mod directory;
pub mod error;
pub mod gpa;
pub mod schedule;

pub use diff::{GradeChange, SemesterKhs, diff_snapshots};
pub use directory::campus_links;
pub use error::AcademicError;
pub use gpa::{compute, round_half_up, round_up_two, target_ips};
pub use schedule::{detect_conflicts, next_class, plan_reminders};
