//! Implementasi `PortalHttp` berbasis `reqwest` (cookie jar di memori).

use std::sync::Arc;
use unimal_net::reqwest;

use crate::BoxFuture;
use crate::error::PortalError;
use crate::session::{PortalHttp, PortalResponse};
use crate::transport::session_client;

/// Klien Portal nyata: cookie jar di memori, tanpa penyimpanan disk.
pub struct ReqwestPortalHttp {
    client: Arc<reqwest::Client>,
}

impl ReqwestPortalHttp {
    /// Membangun klien sesuai kebijakan transport (HTTP hanya bila disetujui).
    pub fn new(allow_insecure_http: bool) -> Result<Self, PortalError> {
        let client = session_client(allow_insecure_http)?;
        Ok(Self {
            client: Arc::new(client),
        })
    }
}

impl PortalHttp for ReqwestPortalHttp {
    fn get(&self, url: String) -> BoxFuture<Result<PortalResponse, PortalError>> {
        let client = Arc::clone(&self.client);
        Box::pin(async move {
            let response = client.get(&url).send().await.map_err(|error| {
                PortalError::Net(unimal_net::NetError::Transport {
                    code: if error.is_timeout() {
                        "timeout".to_owned()
                    } else {
                        "send".to_owned()
                    },
                    retryable: true,
                })
            })?;
            let status = response.status().as_u16();
            let body = response.text().await.map_err(|_| {
                PortalError::Net(unimal_net::NetError::Transport {
                    code: "body".to_owned(),
                    retryable: true,
                })
            })?;
            if body.len() > unimal_net::limits::PORTAL_HTML_LIMIT as usize {
                return Err(PortalError::Net(unimal_net::NetError::TooLarge {
                    limit_bytes: unimal_net::limits::PORTAL_HTML_LIMIT,
                }));
            }
            Ok(PortalResponse { status, body })
        })
    }

    fn post_form(
        &self,
        url: String,
        fields: Vec<(String, String)>,
    ) -> BoxFuture<Result<PortalResponse, PortalError>> {
        let client = Arc::clone(&self.client);
        Box::pin(async move {
            let response = client
                .post(&url)
                .form(&fields)
                .send()
                .await
                .map_err(|error| {
                    PortalError::Net(unimal_net::NetError::Transport {
                        code: if error.is_timeout() {
                            "timeout".to_owned()
                        } else {
                            "send".to_owned()
                        },
                        retryable: false,
                    })
                })?;
            let status = response.status().as_u16();
            let body = response.text().await.map_err(|_| {
                PortalError::Net(unimal_net::NetError::Transport {
                    code: "body".to_owned(),
                    retryable: false,
                })
            })?;
            Ok(PortalResponse { status, body })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_requires_no_network_to_build() {
        let http = ReqwestPortalHttp::new(false).expect("klien");
        assert!(Arc::strong_count(&http.client) >= 1);
        let _ = ReqwestPortalHttp::new(true).expect("klien http");
    }
}
