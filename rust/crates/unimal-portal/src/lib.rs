//! `unimal-portal` — Portal Akademik Unimal: HTTPS-first, pluggable, zero fake data.
#![forbid(unsafe_code)]

pub mod error;
pub mod http;
pub mod parser;
pub mod selectors;
pub mod session;
pub mod snapshot;
pub mod transport;

pub use error::PortalError;
pub use parser::{parse_khs, parse_krs, parse_schedule, ParseOutcome, ParsedKhs};
pub use selectors::{
    import_profile_toml, destination_summary, LoadedProfile, PortalSelectorProfile,
    DEFAULT_PROFILE_TOML,
};
pub use http::ReqwestPortalHttp;
pub use session::{Credentials, PortalHttp, PortalResponse, PortalSession};
pub use transport::{decide_transport, PortalProber, TransportPolicy, INSECURE_WARNING};

/// Future bertipe untuk trait tanpa dependensi tambahan.
pub type BoxFuture<T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send>>;

/// Apakah fitur `test-support` aktif.
#[must_use]
pub fn test_support_enabled() -> bool {
    cfg!(feature = "test-support")
}
