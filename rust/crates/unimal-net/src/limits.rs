//! Pembatas ukuran respons (anti XML/HTML bomb).

use tokio::io::{AsyncRead, AsyncReadExt};

use crate::error::NetError;

/// Batas badan respons OAI-PMH setelah dekompresi: 20 MiB.
pub const OAI_BODY_LIMIT: u64 = 20 * 1024 * 1024;
/// Batas halaman HTML Portal: 5 MiB.
pub const PORTAL_HTML_LIMIT: u64 = 5 * 1024 * 1024;
/// Batas satu lampiran: 150 MiB.
pub const ATTACHMENT_LIMIT: u64 = 150 * 1024 * 1024;
/// Batas satu teks elemen XML: 256 KiB.
pub const ELEMENT_TEXT_LIMIT: usize = 256 * 1024;

/// Membaca seluruh badan dengan batas byte yang ketat.
pub async fn read_limited<R>(reader: &mut R, limit: u64) -> Result<Vec<u8>, NetError>
where
    R: AsyncRead + Unpin,
{
    let mut buffer = Vec::new();
    let mut chunk = vec![0_u8; 64 * 1024];
    loop {
        let read = reader
            .read(&mut chunk)
            .await
            .map_err(|_| NetError::Transport {
                code: "read".to_owned(),
                retryable: true,
            })?;
        if read == 0 {
            break;
        }
        let projected = buffer.len() as u64 + read as u64;
        if projected > limit {
            return Err(NetError::TooLarge { limit_bytes: limit });
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    Ok(buffer)
}

/// Memeriksa `Content-Length` bila ada, sebelum membaca badan.
pub fn check_content_length(declared: Option<u64>, limit: u64) -> Result<(), NetError> {
    match declared {
        Some(value) if value > limit => Err(NetError::TooLarge { limit_bytes: limit }),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declared_length_over_limit_is_rejected() {
        assert!(check_content_length(Some(limits_plus()), OAI_BODY_LIMIT).is_err());
        assert!(check_content_length(Some(10), OAI_BODY_LIMIT).is_ok());
        assert!(check_content_length(None, OAI_BODY_LIMIT).is_ok());
    }

    fn limits_plus() -> u64 {
        OAI_BODY_LIMIT + 1
    }

    #[tokio::test]
    async fn read_limited_stops_at_limit() {
        let payload = vec![b'a'; 4096];
        let mut cursor = std::io::Cursor::new(payload);
        let err = read_limited(&mut cursor, 1024).await;
        assert!(matches!(err, Err(NetError::TooLarge { .. })));
    }

    #[tokio::test]
    async fn read_limited_accepts_under_limit() {
        let payload = vec![b'a'; 1024];
        let mut cursor = std::io::Cursor::new(payload);
        let out = read_limited(&mut cursor, 4096).await.expect("read");
        assert_eq!(out.len(), 1024);
    }
}
