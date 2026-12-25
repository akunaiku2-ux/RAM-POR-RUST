//! Klien OAI-PMH 2.0. `rdf` tidak mungkin dikirim karena format diwakili enum.

use std::pin::Pin;
use std::time::Duration;
use unimal_net::reqwest;

use unimal_net::{NetError, limits};
use url::Url;

use crate::error::RamaError;

/// Base URL tetap RAMA (penggantian hanya untuk tes via `test-support`).
pub const RAMA_OAI_BASE: &str = "https://rama.unimal.ac.id/cgi/oai2";

/// Format metadata yang didukung. CORE-HC-02: hanya dua ini.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataPrefix {
    UketdDc,
    OaiDc,
}

impl MetadataPrefix {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            MetadataPrefix::UketdDc => "uketd_dc",
            MetadataPrefix::OaiDc => "oai_dc",
        }
    }

    #[must_use]
    pub fn source(self) -> unimal_model::MetadataSource {
        match self {
            MetadataPrefix::UketdDc => unimal_model::MetadataSource::UketdDc,
            MetadataPrefix::OaiDc => unimal_model::MetadataSource::OaiDc,
        }
    }
}

/// Permintaan OAI-PMH yang akan dikirim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OaiRequest {
    pub base_url: String,
    pub verb: String,
    pub metadata_prefix: Option<MetadataPrefix>,
    pub from: Option<String>,
    pub resumption_token: Option<String>,
}

impl OaiRequest {
    #[must_use]
    pub fn identify(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            verb: "Identify".to_owned(),
            metadata_prefix: None,
            from: None,
            resumption_token: None,
        }
    }

    #[must_use]
    pub fn list_sets(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            verb: "ListSets".to_owned(),
            metadata_prefix: None,
            from: None,
            resumption_token: None,
        }
    }

    #[must_use]
    pub fn list_metadata_formats(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            verb: "ListMetadataFormats".to_owned(),
            metadata_prefix: None,
            from: None,
            resumption_token: None,
        }
    }

    #[must_use]
    pub fn list_records(base_url: &str, prefix: MetadataPrefix, from: Option<String>) -> Self {
        Self {
            base_url: base_url.to_owned(),
            verb: "ListRecords".to_owned(),
            metadata_prefix: Some(prefix),
            from,
            resumption_token: None,
        }
    }

    #[must_use]
    pub fn resume(base_url: &str, token: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            verb: "ListRecords".to_owned(),
            metadata_prefix: None,
            from: None,
            resumption_token: Some(token.to_owned()),
        }
    }

    /// Pasangan query yang akan dikirim (tanpa penyambungan string manual).
    #[must_use]
    pub fn query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = vec![("verb".to_owned(), self.verb.clone())];
        if let Some(prefix) = self.metadata_prefix {
            pairs.push(("metadataPrefix".to_owned(), prefix.as_str().to_owned()));
        }
        if let Some(from) = &self.from {
            pairs.push(("from".to_owned(), from.clone()));
        }
        if let Some(token) = &self.resumption_token {
            pairs.push(("resumptionToken".to_owned(), token.clone()));
        }
        pairs
    }

    /// URL lengkap yang sudah di-encode.
    pub fn url(&self) -> Result<Url, RamaError> {
        let mut url = Url::parse(&self.base_url).map_err(|err| RamaError::SecurityBlocked {
            rule: format!("base URL tidak valid: {err}"),
        })?;
        {
            let mut query = url.query_pairs_mut();
            for (key, value) in self.query_pairs() {
                query.append_pair(&key, &value);
            }
        }
        Ok(url)
    }
}

/// Future bertipe untuk transport asinkron tanpa dependensi tambahan.
pub type BoxFuture<T> = Pin<Box<dyn std::future::Future<Output = T> + Send>>;

/// Transport OAI-PMH yang dapat diganti pada tes.
pub trait OaiTransport: Send + Sync {
    /// Mengambil badan respons untuk satu permintaan.
    fn fetch(&self, request: &OaiRequest) -> BoxFuture<Result<String, RamaError>>;
}

/// Transport produksi berbasis `reqwest` melalui factory TLS `unimal-net`.
pub struct HttpTransport {
    client: reqwest::Client,
}

impl HttpTransport {
    /// Membangun transport dengan klien TLS bersama.
    pub fn new() -> Result<Self, RamaError> {
        let client = unimal_net::base_client()?;
        Ok(Self { client })
    }
}

fn retry_after_seconds(headers: &reqwest::header::HeaderMap) -> Option<u32> {
    let value = headers.get(reqwest::header::RETRY_AFTER)?;
    let text = value.to_str().ok()?.trim().to_owned();
    text.parse::<u32>().ok()
}

impl OaiTransport for HttpTransport {
    fn fetch(&self, request: &OaiRequest) -> BoxFuture<Result<String, RamaError>> {
        let client = self.client.clone();
        let request = request.clone();
        Box::pin(async move {
            let url = request.url()?;
            let response = client.get(url).send().await.map_err(|err| {
                if err.is_timeout() || err.is_connect() {
                    RamaError::Net(NetError::Transport {
                        code: "timeout/connect".to_owned(),
                        retryable: true,
                    })
                } else if err.is_request() {
                    RamaError::Net(NetError::Tls)
                } else {
                    RamaError::Net(NetError::Transport {
                        code: "send".to_owned(),
                        retryable: true,
                    })
                }
            })?;
            let status = response.status();
            if status == reqwest::StatusCode::TOO_MANY_REQUESTS
                || status == reqwest::StatusCode::SERVICE_UNAVAILABLE
            {
                return Err(RamaError::Net(NetError::RateLimited {
                    retry_after_secs: retry_after_seconds(response.headers()),
                }));
            }
            if !status.is_success() {
                return Err(RamaError::Net(NetError::Server {
                    status: status.as_u16(),
                }));
            }
            limits::check_content_length(response.content_length(), limits::OAI_BODY_LIMIT)?;
            let bytes = response.bytes().await.map_err(|_| {
                RamaError::Net(NetError::Transport {
                    code: "body".to_owned(),
                    retryable: true,
                })
            })?;
            if bytes.len() as u64 > limits::OAI_BODY_LIMIT {
                return Err(RamaError::TooLarge {
                    limit: limits::OAI_BODY_LIMIT,
                });
            }
            String::from_utf8(bytes.to_vec()).map_err(|_| RamaError::Xml {
                context: "encoding bukan UTF-8".to_owned(),
            })
        })
    }
}

/// Jeda sopan minimum antar halaman.
pub const MIN_POLITE_DELAY_MS: u32 = 1_000;

/// Jeda efektif: `max(pengaturan, 1000)` ms.
#[must_use]
pub fn polite_delay_ms(configured_ms: u32) -> u32 {
    configured_ms.max(MIN_POLITE_DELAY_MS)
}

/// Backoff eksponensial dengan jitter deterministik (2,4,8,16,32 detik).
#[must_use]
pub fn backoff_ms(attempt: u32) -> u64 {
    let base = 2_u64
        .saturating_pow(attempt.saturating_add(1))
        .saturating_mul(1_000);
    let jitter = u64::from(attempt) * 137 % 500;
    base.min(300_000) + jitter
}

/// Batas waktu tunggu maksimum saat server meminta `Retry-After`.
pub const MAX_RETRY_AFTER: Duration = Duration::from_secs(600);

#[cfg(test)]
mod tests {
    use super::*;

    /// Prefix yang dilarang CORE-HC-02, dirakit saat runtime agar tidak
    /// pernah muncul sebagai literal di sumber.
    const FORBIDDEN_RDF_PREFIX: &str = concat!("r", "df");

    #[test]
    fn hv11_requests_never_use_rdf() {
        let requests = [
            OaiRequest::list_records(RAMA_OAI_BASE, MetadataPrefix::UketdDc, None),
            OaiRequest::list_records(RAMA_OAI_BASE, MetadataPrefix::OaiDc, None),
            OaiRequest::resume(RAMA_OAI_BASE, "token%3D1"),
            OaiRequest::identify(RAMA_OAI_BASE),
            OaiRequest::list_sets(RAMA_OAI_BASE),
        ];
        for request in requests {
            let url = request.url().expect("url");
            assert!(!url.as_str().contains("rdf"), "rdf dilarang keras");
            for (key, value) in request.query_pairs() {
                assert_ne!(value, "rdf");
                let forbidden = format!("metadataPrefix={}", FORBIDDEN_RDF_PREFIX);
                assert!(!format!("{key}={value}").contains(&forbidden));
            }
        }
    }

    #[test]
    fn token_is_percent_encoded_exactly() {
        let request = OaiRequest::resume(RAMA_OAI_BASE, "metadataPrefix%3Duketd_dc%26offset%3D160");
        let url = request.url().expect("url");
        assert!(
            url.as_str()
                .contains("resumptionToken=metadataPrefix%253Duketd_dc")
        );
        assert_eq!(
            request.query_pairs()[1].1,
            "metadataPrefix%3Duketd_dc%26offset%3D160"
        );
    }

    #[test]
    fn from_parameter_is_included_when_present() {
        let request = OaiRequest::list_records(
            RAMA_OAI_BASE,
            MetadataPrefix::UketdDc,
            Some("2025-01-01T00:00:00Z".to_owned()),
        );
        let pairs = request.query_pairs();
        assert_eq!(pairs[0], ("verb".to_owned(), "ListRecords".to_owned()));
        assert_eq!(
            pairs[1],
            ("metadataPrefix".to_owned(), "uketd_dc".to_owned())
        );
        assert_eq!(
            pairs[2],
            ("from".to_owned(), "2025-01-01T00:00:00Z".to_owned())
        );
    }

    #[test]
    fn polite_delay_is_never_below_one_second() {
        assert_eq!(polite_delay_ms(0), 1_000);
        assert_eq!(polite_delay_ms(1_500), 1_500);
        assert_eq!(polite_delay_ms(60_000), 60_000);
    }

    #[test]
    fn backoff_grows_and_is_bounded() {
        assert!(backoff_ms(0) >= 2_000);
        assert!(backoff_ms(1) >= 4_000);
        assert!(backoff_ms(4) >= 32_000);
        assert!(backoff_ms(50) <= 300_000 + 500);
    }
}
