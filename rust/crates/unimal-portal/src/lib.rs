//! `unimal-portal` — Portal Akademik Unimal: HTTPS-first, pluggable, zero fake data.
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

pub mod error;
pub mod http;
pub mod parser;
pub mod selectors;
pub mod session;
pub mod snapshot;
pub mod transport;

pub use error::PortalError;
pub use http::ReqwestPortalHttp;
pub use parser::{ParseOutcome, ParsedKhs, parse_khs, parse_krs, parse_schedule};
pub use selectors::{
    DEFAULT_PROFILE_TOML, LoadedProfile, PortalSelectorProfile, destination_summary,
    import_profile_toml,
};
pub use session::{Credentials, PortalHttp, PortalResponse, PortalSession};
pub use transport::{INSECURE_WARNING, PortalProber, TransportPolicy, decide_transport};

/// Future bertipe untuk trait tanpa dependensi tambahan.
pub type BoxFuture<T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send>>;

/// Apakah fitur `test-support` aktif.
#[must_use]
pub fn test_support_enabled() -> bool {
    cfg!(feature = "test-support")
}
