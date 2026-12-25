//! `unimal-core` — facade `UnimalEngine`, event bus, logger, dan pemeriksaan mandiri.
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

pub mod config;
pub mod engine;
pub mod error;
pub mod events;
pub mod logger;
pub mod selfcheck;

pub use config::EngineConfig;
pub use engine::{EngineClock, SystemEngineClock, UnimalEngine};
pub use error::UnimalError;
pub use events::{CoreEvent, EventBus};
pub use logger::{RingLogger, redact};
pub use selfcheck::SelfCheckItem;
