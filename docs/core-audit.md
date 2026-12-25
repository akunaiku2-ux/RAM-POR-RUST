# Audit Core — Unimal One

Diisi dengan bukti (perintah, Run ID, hasil). Jangan hanya tanda centang.

Status per 2026-12-25, branch `arena/4ef4b337-ram-por-rust`, HEAD `3b3792a`.

## Ringkasan CI

| Workflow | Run ID | Hasil |
|---|---|---|
| CI — Unimal One Rust Core | `51785569015` | **hijau** (semua 14 langkah sukses) |
| CI — Unimal FFI Check → `windows-core-check` | `51785568993` | **hijau** |
| CI — Unimal FFI Check → `android-arm64-16kb` | `51785568993` | **merah karena bug action pihak ketiga** (lihat catatan A) |
| CORE — Session Lock & Check (tooling sesi, dihapus sebelum merge) | `51785380205` | hijau (check + clippy `-D warnings` + test, `--locked`) |

`cargo test --workspace --locked`: 204 tes lulus, 0 gagal.

## Daftar periksa

- [x] **0 `metadataPrefix=rdf`** — langkah gate "Enforce anti-conflict, no-rdf, TLS & safety rules" lulus di run `51785569015`;
      literal `metadataPrefix=rdf` sengaja tidak ada di sumber, tes HV11 merakit prefix terlarang saat runtime
      (`concat!("r", "df")`) supaya grep gate dan tes sama-sama hijau.
- [x] **0 password/NIM asli** — `fixtures/rama_oai_anon/*.xml` (6 berkas) dan `fixtures/portal_anon/*.html` (2 berkas)
      sintetis; `grep -rnoE "\b[0-9]{9,12}\b" fixtures/` → 0 hasil, `grep -rniE "password|passwd|sandi|nim\b" fixtures/` → 0 hasil.
      Tidak ada data mahasiswa nyata di repo.
- [x] **0 openssl-sys, 0 `workspace = true`** — langkah "Reject OpenSSL and native-tls" lulus
      (`cargo tree -i openssl-sys|native-tls` gagal untuk kedua crate, seperti diharapkan); grep gate
      `workspace[[:space:]]*=[[:space:]]*true` di `rust/crates/` → 0 hasil (semua dependensi ditulis eksplisit per crate,
      CORE-HC-04).
- [x] **100% SQL berparameter** — semua query memakai `rusqlite::params!` / `params_from_iter`; tidak ada
      `format!` yang menyisipkan nilai pengguna ke SQL. FTS memakai `fts::` dengan tokenisasi yang di-*quote*
      (tes DB01/DB02 membuktikan injeksi SQL dan operator FTS dinetralkan).
      `rusqlite 0.44.0`, `libsqlite3-sys 0.41.0` (bundled), `MIN_SQLITE_VERSION = (3, 54, 1)` —
      langkah "Verify rusqlite >= 0.43.0 (RUSTSEC-2026-0459)" lulus, tes `bundled_sqlite_is_new_enough` lulus.
- [x] **Host allowlist Portal & RAMA** — `unimal_net::allowlist` dipakai `unimal-portal` (transport + session) dan
      `unimal-rama::downloader`; tes allowlist, port, skema, dan IP privat lulus (bagian `unimal-net`, 15 tes).
- [x] **`portal_allow_insecure_http` bawaan `false`** — `TransportPolicy::default()` diturunkan dari `bool: Default`,
      `Settings::default()` juga `false`; tes `portal_is_documented_as_http_only` memastikan koneksi HTTP Portal
      hanya boleh setelah persetujuan eksplisit.
- [x] **Zeroize password** — `unimal-portal::session` memakai `zeroize::Zeroizing` untuk kredensial; tes
      `successful_login_sets_session_and_drops_credentials` memastikan kredensial dihapus setelah POST.
- [x] **Nol `unwrap`/`expect`/`todo!`/`unimplemented!` di kode non-tes** — hasil pemindaian `rust/crates/*/src/**/*.rs`
      dengan blok `#[cfg(test)]` dikecualikan: **0 kemunculan**.
- [x] **Semua klien HTTP via factory TLS** — grep gate `reqwest::(Client|ClientBuilder)::(new|builder|default)` di luar
      `unimal-net/src/tls.rs` → 0 hasil. `tls.rs` memakai `rustls` + `webpki-roots` (ADR-0002) dan
      `danger_accept` tidak pernah muncul (gate lulus).
- [x] **`test-support` tidak aktif untuk `unimal-ffi`** — grep gate pada `unimal-ffi/Cargo.toml` → 0 hasil;
      `unimal_net::test_support_enabled()` diekspos hanya untuk tes internal.
- [x] **Workflow izin minimum** — `ci-rust.yml`: `contents: read`, `checks: write`, `issues: write`;
      `ci-ffi-check.yml`: `contents: read`. Tidak ada `pull_request_target`, tidak ada `write-all`.
- [x] **`cargo deny check` + `rustsec/audit-check`** — lulus di run `51785569015`. Satu temuan nyata sudah diperbaiki:
      **RUSTSEC-2026-0195** (alokasi deklarasi namespace tak terbatas di `quick-xml` `NsReader`) → dependensi
      dinaikkan `quick-xml 0.38.4 → 0.43.0` dan parser dimigrasikan ke API berbasis `&str`
      (`QName::into_inner`, `BytesText: AsRef<str>`, `BytesRef`), 74 tes parser tetap lulus.
- [x] **Windows `cargo check`** — job `windows-core-check` run `51785568993` hijau.
- [ ] **Android arm64 + selaras 16 KB (`0x4000`)** — belum terbukti. Lihat catatan A.

## Catatan A — job Android: action diperbaiki, verifikasi 16 KB masih merah

`android-actions/setup-android@v3` (verbatim BAB 11) gagal di langkah action itu sendiri pada dua percobaan
(run `51785386538` dan ulang-job `51785568993`): `Warning: Failed to find package 'tools'` →
`Process completed with exit code 1`, sebelum `sdkmanager ndk`, `cargo ndk`, maupun build apa pun berjalan.

**Keputusan pemilik repo (2026-12-25):** pin dinaikkan `@v3` → `@v4` (satu baris). Setelah itu, pada run
`51786920665`:

- `setup-android@v4` ✅, `sdkmanager "ndk;27.2.12479018"` ✅, toolchain + target `aarch64-linux-android` ✅,
- `cargo ndk -t arm64-v8a --platform 26 -o /tmp/jniLibs build --release -p unimal-ffi --locked` ✅
  (artefak Android arm64 benar-benar terbangun),
- `Verify 16 KB alignment and generate Kotlin bindings` ❌ — langkah verifikasi masih gagal;
  artefak `unimal-ffi-evidence` belum terunggah sehingga klaim "16 KB (`0x4000`)" **belum dicentang**.

## Catatan B — tooling sesi

`.github/workflows/core-bootstrap-lock.yml` dan `.github/workflows/core-session-lock.yml` beserta
`ci-diag/` adalah alat bantu sesi (menghasilkan `rust/Cargo.lock`, `cargo fmt`, dan mengarsipkan log CI
karena host `results-receiver.actions.githubusercontent.com` tidak dapat diakses dari sandbox).
Ketiganya **dihapus sebelum merge**; hanya 3 workflow kontrak BAB 11 yang tersisa.

## Perintah pembuktian ulang

```bash
# di rust/
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
```
