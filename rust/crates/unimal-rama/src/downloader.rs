//! Unduhan lampiran dengan anti-SSRF, verifikasi magic bytes, dan cache LRU.

use std::io::Write;
use std::path::{Path, PathBuf};
use unimal_net::reqwest;

use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use unimal_net::allowlist::{HostAllowlist, SchemePolicy, validate_url};
use unimal_net::{NetError, limits};

use crate::attachments::sanitize_filename;
use crate::error::RamaError;

/// Allowlist unduhan: `rama.unimal.ac.id` dan anggota `*.unimal.ac.id`.
#[must_use]
pub fn download_allowlist() -> HostAllowlist {
    HostAllowlist::new(&["rama.unimal.ac.id"], &["unimal.ac.id"])
}

/// Validasi URL lampiran sebelum diunduh (dilakukan ulang pada setiap redirect).
pub fn validate_attachment_url(raw: &str) -> Result<url::Url, RamaError> {
    let upgraded = unimal_net::allowlist::upgrade_rama_scheme(raw);
    let url = validate_url(&upgraded, &download_allowlist(), SchemePolicy::HttpsOnly)?;
    Ok(url)
}

/// Nama berkas tujuan: `<eprint_id>/<slot>_<nama_aman>`.
#[must_use]
pub fn cache_relative_path(eprint_id: i64, doc_slot: Option<u32>, file_name: &str) -> PathBuf {
    let safe_name = sanitize_filename(file_name);
    let slot = doc_slot
        .map(|value| value.to_string())
        .unwrap_or_else(|| "x".to_owned());
    PathBuf::from(eprint_id.to_string()).join(format!("{slot}_{safe_name}"))
}

/// Verifikasi magic bytes sesuai jenis berkas.
pub fn verify_magic(extension: &str, bytes: &[u8]) -> Result<(), RamaError> {
    let ok = match extension {
        "pdf" => bytes.starts_with(b"%PDF-"),
        "docx" => bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04]),
        "doc" => bytes.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]),
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(RamaError::SecurityBlocked {
            rule: format!("magic bytes tidak cocok untuk .{extension}"),
        })
    }
}

/// Satu entri cache untuk perencanaan LRU.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CacheEntry {
    pub path: String,
    pub size_bytes: u64,
    pub last_accessed_ms: i64,
    pub bookmarked: bool,
}

/// Merencanakan penghapusan LRU agar total kembali di bawah kuota.
///
/// Berkas yang baru diunduh (`protected`) tidak pernah dihapus, dan berkas milik
/// record ber-bookmark dihapus paling akhir.
#[must_use]
pub fn plan_eviction(
    entries: &[CacheEntry],
    quota_bytes: u64,
    protected: Option<&str>,
) -> Vec<String> {
    let mut total: u64 = entries.iter().map(|entry| entry.size_bytes).sum();
    if total <= quota_bytes {
        return Vec::new();
    }
    let mut candidates: Vec<&CacheEntry> = entries
        .iter()
        .filter(|entry| Some(entry.path.as_str()) != protected)
        .collect();
    candidates.sort_by(|a, b| {
        a.bookmarked
            .cmp(&b.bookmarked)
            .then(a.last_accessed_ms.cmp(&b.last_accessed_ms))
    });
    let mut removed = Vec::new();
    for entry in candidates {
        if total <= quota_bytes {
            break;
        }
        total = total.saturating_sub(entry.size_bytes);
        removed.push(entry.path.clone());
    }
    removed
}

/// Menulis badan ke berkas `.part` lalu mengganti nama secara atomik.
pub fn commit_part_file(part: &Path, final_path: &Path, bytes: &[u8]) -> Result<String, RamaError> {
    if let Some(parent) = final_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    {
        let mut file = std::fs::File::create(part)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    std::fs::rename(part, final_path)?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        hex.push_str(&format!("{byte:02x}"));
    }
    Ok(hex)
}

/// Membersihkan berkas `.part` yatim pada direktori cache.
pub fn clean_orphan_parts(cache_dir: &Path) -> Result<u32, RamaError> {
    let mut removed = 0_u32;
    let Ok(entries) = std::fs::read_dir(cache_dir) else {
        return Ok(0);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("part")
            && std::fs::remove_file(&path).is_ok()
        {
            removed += 1;
        }
    }
    Ok(removed)
}

/// Satu permintaan unduhan yang sudah divalidasi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadPlan {
    pub url: String,
    pub relative_path: PathBuf,
    pub extension: String,
    pub max_bytes: u64,
}

/// Merencanakan unduhan satu lampiran.
pub fn plan_download(
    raw_url: &str,
    eprint_id: i64,
    doc_slot: Option<u32>,
    file_name: &str,
    extension: &str,
    quota_bytes: u64,
) -> Result<DownloadPlan, RamaError> {
    if extension == "other" {
        return Err(RamaError::SecurityBlocked {
            rule: "jenis berkas tidak diunduh".to_owned(),
        });
    }
    let url = validate_attachment_url(raw_url)?;
    Ok(DownloadPlan {
        url: url.to_string(),
        relative_path: cache_relative_path(eprint_id, doc_slot, file_name),
        extension: extension.to_owned(),
        max_bytes: limits::ATTACHMENT_LIMIT.min(quota_bytes.max(1)),
    })
}

/// Mengunduh satu lampiran ke direktori cache dengan validasi penuh.
pub async fn download_attachment(
    client: &reqwest::Client,
    plan: &DownloadPlan,
    cache_dir: &Path,
) -> Result<PathBuf, RamaError> {
    download_attachment_cancellable(client, plan, cache_dir, &CancellationToken::new()).await
}

/// Seperti [`download_attachment`], tetapi dapat dibatalkan di tengah badan respons.
///
/// Badan dibaca per potongan (`Response::chunk`) sehingga:
/// 1. pembatalan menimpa berkas `.part` lebih cepat daripada menunggu seluruh unduhan;
/// 2. kuota ditegakkan **selama** transfer, bukan hanya dari `Content-Length`.
pub async fn download_attachment_cancellable(
    client: &reqwest::Client,
    plan: &DownloadPlan,
    cache_dir: &Path,
    cancel: &CancellationToken,
) -> Result<PathBuf, RamaError> {
    if cancel.is_cancelled() {
        return Err(RamaError::Cancelled);
    }
    let mut response = client
        .get(&plan.url)
        .send()
        .await
        .map_err(|err| map_reqwest_error(&err))?;
    let status = response.status();
    if !status.is_success() {
        return Err(RamaError::Net(NetError::Server {
            status: status.as_u16(),
        }));
    }
    limits::check_content_length(response.content_length(), plan.max_bytes)?;
    let mut bytes: Vec<u8> = Vec::new();
    loop {
        if cancel.is_cancelled() {
            return Err(RamaError::Cancelled);
        }
        let chunk = response.chunk().await.map_err(|_| {
            RamaError::Net(NetError::Transport {
                code: "body".to_owned(),
                retryable: true,
            })
        })?;
        let Some(chunk) = chunk else { break };
        if bytes.len() as u64 + chunk.len() as u64 > plan.max_bytes {
            return Err(RamaError::TooLarge {
                limit: plan.max_bytes,
            });
        }
        bytes.extend_from_slice(&chunk);
    }
    if cancel.is_cancelled() {
        return Err(RamaError::Cancelled);
    }
    finalise_download(&bytes, plan, cache_dir)
}

/// Memvalidasi badan unduhan lalu menulisnya secara atomik (cek ukuran → magic → `.part`).
fn finalise_download(
    bytes: &[u8],
    plan: &DownloadPlan,
    cache_dir: &Path,
) -> Result<PathBuf, RamaError> {
    if bytes.len() as u64 > plan.max_bytes {
        return Err(RamaError::TooLarge {
            limit: plan.max_bytes,
        });
    }
    verify_magic(&plan.extension, bytes)?;
    let final_path = cache_dir.join(&plan.relative_path);
    let mut part = final_path.clone();
    part.set_extension("part");
    let result = commit_part_file(&part, &final_path, bytes);
    if result.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    result?;
    Ok(final_path)
}

fn map_reqwest_error(err: &reqwest::Error) -> RamaError {
    if err.is_timeout() || err.is_connect() {
        RamaError::Net(NetError::Transport {
            code: "timeout/connect".to_owned(),
            retryable: true,
        })
    } else {
        RamaError::Net(NetError::Transport {
            code: "send".to_owned(),
            retryable: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dl01_dl02_urls_are_validated() {
        assert!(validate_attachment_url("https://127.0.0.1/a.pdf").is_err());
        assert!(validate_attachment_url("https://unimal.ac.id.evil.example/a.pdf").is_err());
        assert!(validate_attachment_url("http://rama.unimal.ac.id/a.pdf").is_ok());
        assert!(validate_attachment_url("https://rama.unimal.ac.id/id/eprint/3/1/a.pdf").is_ok());
        assert!(validate_attachment_url("https://evil.example/a.pdf").is_err());
    }

    #[test]
    fn dl03_dl04_magic_bytes_are_verified() {
        assert!(verify_magic("pdf", b"%PDF-1.7\n").is_ok());
        assert!(verify_magic("pdf", b"<html>").is_err());
        assert!(verify_magic("docx", &[0x50, 0x4B, 0x03, 0x04, 0x14]).is_ok());
        assert!(verify_magic("doc", &[0xD0, 0xCF, 0x11, 0xE0]).is_ok());
        assert!(verify_magic("other", b"x").is_err());
    }

    #[test]
    fn dl06_lru_prefers_oldest_and_spares_bookmarks() {
        let entries = vec![
            CacheEntry {
                path: "a".to_owned(),
                size_bytes: 60,
                last_accessed_ms: 10,
                bookmarked: false,
            },
            CacheEntry {
                path: "b".to_owned(),
                size_bytes: 60,
                last_accessed_ms: 5,
                bookmarked: true,
            },
            CacheEntry {
                path: "c".to_owned(),
                size_bytes: 60,
                last_accessed_ms: 1,
                bookmarked: false,
            },
        ];
        let removed = plan_eviction(&entries, 70, None);
        assert!(removed.contains(&"c".to_owned()));
        assert!(!removed.contains(&"b".to_owned()));

        let removed = plan_eviction(&entries, 130, Some("c"));
        assert_eq!(removed, vec!["a".to_owned()]);
    }

    #[test]
    fn files_under_quota_are_untouched() {
        let entries = vec![CacheEntry {
            path: "a".to_owned(),
            size_bytes: 10,
            last_accessed_ms: 1,
            bookmarked: false,
        }];
        assert!(plan_eviction(&entries, 100, None).is_empty());
    }

    #[test]
    fn dl07_cache_paths_are_sanitised() {
        let path = cache_relative_path(3, Some(1), "..\\..\\CON.pdf");
        let text = path.to_string_lossy().to_string();
        assert!(!text.contains(".."));
        assert!(text.starts_with('3'));
        assert!(text.ends_with("_CON.pdf"));
    }

    #[test]
    fn plans_reject_unknown_types_and_bad_hosts() {
        assert!(
            plan_download(
                "https://rama.unimal.ac.id/a.pdf",
                1,
                Some(1),
                "a.pdf",
                "other",
                1_000
            )
            .is_err()
        );
        assert!(
            plan_download(
                "https://evil.example/a.pdf",
                1,
                Some(1),
                "a.pdf",
                "pdf",
                1_000
            )
            .is_err()
        );
        let plan = plan_download(
            "https://rama.unimal.ac.id/id/eprint/1/1/a.pdf",
            1,
            Some(1),
            "a.pdf",
            "pdf",
            limits::ATTACHMENT_LIMIT * 2,
        )
        .expect("plan");
        assert_eq!(plan.max_bytes, limits::ATTACHMENT_LIMIT);
    }

    fn dl05_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("unimal-dl05-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("9/1")).expect("dir");
        dir
    }

    fn dl05_plan(url: String, max_bytes: u64) -> DownloadPlan {
        DownloadPlan {
            url,
            relative_path: PathBuf::from("9/1/besar.pdf"),
            extension: "pdf".to_owned(),
            max_bytes,
        }
    }

    /// Server mock lokal: 4096 byte dengan `Content-Length` jujur, kuota 1024 byte.
    #[tokio::test]
    async fn dl05_declared_length_over_quota_is_cancelled() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("alamat");
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            // Baca permintaan sampai header selesai: menulis respons sebelum permintaan
            // terbaca membuat Windows mengirim RST saat klien masih mengirim (galat "send").
            let mut request = Vec::new();
            let mut chunk = [0_u8; 1_024];
            loop {
                match socket.read(&mut chunk).await {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        request.extend_from_slice(&chunk[..read]);
                        if request.windows(4).any(|window| window == b"\r\n\r\n") {
                            break;
                        }
                    }
                }
            }
            let body = vec![b'%'; 4_096];
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/pdf\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(&body).await;
            // Biarkan koneksi hidup sesaat agar klien sempat membaca header & membatalkan.
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            let _ = socket.shutdown().await;
        });

        let dir = dl05_dir("declared");
        let client = unimal_net::base_client().expect("klien");
        let plan = dl05_plan(format!("http://{addr}/id/eprint/9/1/besar.pdf"), 1_024);
        let error = download_attachment(&client, &plan, &dir)
            .await
            .expect_err("harus dibatalkan");
        assert!(
            matches!(
                error,
                RamaError::Net(NetError::TooLarge { .. }) | RamaError::TooLarge { .. }
            ),
            "galat tak terduga: {error:?}"
        );
        assert!(
            !dir.join("9/1/besar.part").exists(),
            "berkas .part tertinggal"
        );
        assert!(
            !dir.join("9/1/besar.pdf").exists(),
            "berkas final tidak boleh ada"
        );
        assert_eq!(std::fs::read_dir(dir.join("9/1")).expect("ls").count(), 0);
        server.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Pembatalan sebelum mulai: tidak ada permintaan jaringan, tidak ada berkas.
    #[tokio::test]
    async fn dl08_cancelled_before_start_sends_nothing() {
        let dir = dl05_dir("cancel-start");
        let cancel = CancellationToken::new();
        cancel.cancel();
        let client = unimal_net::base_client().expect("klien");
        let plan = dl05_plan(
            "https://rama.unimal.ac.id/id/eprint/9/1/besar.pdf".to_owned(),
            1_024,
        );
        let error = download_attachment_cancellable(&client, &plan, &dir, &cancel)
            .await
            .expect_err("dibatalkan");
        assert!(matches!(error, RamaError::Cancelled), "{error:?}");
        assert_eq!(std::fs::read_dir(dir.join("9/1")).expect("ls").count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Pembatalan di tengah badan respons menghentikan transfer dan tidak menulis berkas.
    #[tokio::test]
    async fn dl08_cancel_mid_body_stops_transfer() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        use tokio::sync::oneshot;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind");
        let addr = listener.local_addr().expect("alamat");
        let (release_tx, release_rx) = oneshot::channel::<()>();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut request = Vec::new();
            let mut chunk = [0_u8; 1_024];
            loop {
                match socket.read(&mut chunk).await {
                    Ok(0) | Err(_) => break,
                    Ok(read) => {
                        request.extend_from_slice(&chunk[..read]);
                        if request.windows(4).any(|window| window == b"\r\n\r\n") {
                            break;
                        }
                    }
                }
            }
            let head = "HTTP/1.1 200 OK\r\nContent-Type: application/pdf\r\n\
                        Content-Length: 4096\r\n\r\n";
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(&vec![b'%'; 512]).await;
            let _ = socket.flush().await;
            // Tunggu hingga penguji membatalkan sebelum sisa badan dikirim.
            let _ = release_rx.await;
            let _ = socket.write_all(&vec![b'%'; 3_584]).await;
            let _ = socket.shutdown().await;
        });

        let dir = dl05_dir("cancel-mid");
        let cancel = CancellationToken::new();
        let client = unimal_net::base_client().expect("klien");
        let plan = dl05_plan(
            format!("http://{addr}/id/eprint/9/1/besar.pdf"),
            150 * 1024 * 1024,
        );
        let task = {
            let cancel = cancel.clone();
            let dir = dir.clone();
            tokio::spawn(async move {
                download_attachment_cancellable(&client, &plan, &dir, &cancel).await
            })
        };
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        cancel.cancel();
        let _ = release_tx.send(());
        let error = task.await.expect("join").expect_err("dibatalkan");
        assert!(matches!(error, RamaError::Cancelled), "{error:?}");
        assert_eq!(std::fs::read_dir(dir.join("9/1")).expect("ls").count(), 0);
        server.abort();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Badan yang dilaporkan tanpa `Content-Length` tetap dipotong oleh cek ukuran.
    #[test]
    fn dl05_body_over_quota_is_not_committed() {
        let dir = dl05_dir("body");
        let plan = dl05_plan(
            "https://rama.unimal.ac.id/id/eprint/9/1/besar.pdf".to_owned(),
            1_024,
        );
        let oversized = vec![b'%'; 2_048];
        let error = finalise_download(&oversized, &plan, &dir).expect_err("harus dibatalkan");
        assert!(
            matches!(error, RamaError::TooLarge { limit: 1_024 }),
            "{error:?}"
        );
        assert_eq!(std::fs::read_dir(dir.join("9/1")).expect("ls").count(), 0);

        let accepted = vec![b'%'; 512];
        let error = finalise_download(&accepted, &plan, &dir).expect_err("bukan PDF");
        assert!(
            matches!(error, RamaError::SecurityBlocked { .. }),
            "{error:?}"
        );
        assert_eq!(std::fs::read_dir(dir.join("9/1")).expect("ls").count(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn part_files_are_cleaned() {
        let dir = std::env::temp_dir().join(format!("unimal-parts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        std::fs::write(dir.join("a.part"), b"x").expect("write");
        std::fs::write(dir.join("b.pdf"), b"x").expect("write");
        let removed = clean_orphan_parts(&dir).expect("clean");
        assert_eq!(removed, 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
