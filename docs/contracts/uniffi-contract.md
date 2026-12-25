# Kontrak UniFFI — Unimal One

- UniFFI 0.32.2, `uniffi::setup_scaffolding!()`, async_runtime tokio.
- Tipe FFI dipetakan di `unimal-ffi`; `unimal-core` tidak bergantung pada tipe UniFFI (windows/ memakai langsung).
- Semua fungsi gagal → Result<_, FfiError>; panic → FfiError::Internal (catch_unwind).
- Semua nilai kembalian berstruktur adalah **JSON** (`serde`), termasuk enum: `get_selector_profile_status`
  mengembalikan `"unverified_default"`, bukan `UnverifiedDefault` (ADR-0010).
- I/O async; tidak ada blokir main thread. Daftar besar berhalaman. Waktu epoch ms UTC.
- Listener Weak, dilepas pada shutdown().
- Raw FD: Kotlin detachFd() → Rust tutup tepat sekali; FD negatif ditolak; tidak diekspos di Windows.
  Jalur `unsafe` ini diuji oleh `ff04_fd_paths_write_and_reject_invalid_fd` (CORE-HC-19).
- Metode async yang mengembalikan hasil: `probe_portal_transport`, `portal_login_and_sync`
  (Kotlin `suspend`; JSON). Operasi latar: `start_rama_sync`, `start_rama_sets_sync`,
  `start_download_attachment` (hasil lewat event).
- Binding Kotlin memerlukan JNA di Android; versi minimum & ProGuard/R8 dicatat di sini (JNA 5.14.0+, keep uniffi).
- Binding Kotlin dan .so dari commit yang sama (ci-ffi-check).
- Cara windows/ mengimpor crate: path dependency ke `rust/crates/unimal-core` (workspace independen, NO workspace=true).
- Generate: `cargo run -p uniffi-bindgen -- generate --library <so> --language kotlin --out-dir <out>`
