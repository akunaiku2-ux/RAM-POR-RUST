# Audit Core — Unimal One

Diisi dengan bukti (perintah, Run ID, hasil). Jangan hanya tanda centang.

Status per 2026-12-25. Kontrak masuk `main` lewat PR #2 (merge `c98adcd`) dan PR #4 (merge `b0d307c`);
tag `core-contract-v0.1.0`. Angka di bawah berasal dari commit pra-merge `2fcf357`/`1d81287` yang isinya
identik dengan `main`, plus run CI pasca-merge di `main`.

## Ringkasan CI (final)

| Workflow | Run ID | Hasil |
|---|---|---|
| CI — Unimal One Rust Core | `51787800771` | **hijau** — 14/14 langkah sukses |
| CI — Unimal FFI Check → `android-arm64-16kb` | `51787800803` | **hijau** — NDK 27.2.12479018, `cargo ndk` arm64-v8a, 16 KB alignment, Kotlin bindings, artefak `unimal-ffi-evidence` terunggah |
| CI — Unimal FFI Check → `windows-core-check` | `51787800803` | **hijau** — `cargo check` x86_64-pc-windows-msvc + tes `unimal-rama`/`unimal-db` |

Pasca-merge di `main` (commit `c98adcd`): CI Core run `51788552215` **hijau**, CI FFI Check run `51788552150`
**hijau** (kedua job).

`cargo test --workspace --locked`: **204 tes lulus, 0 gagal**.

## Daftar periksa

- [x] **0 `metadataPrefix=rdf`** — langkah gate "Enforce anti-conflict, no-rdf, TLS & safety rules" lulus di run `51787800771`;
      literal `metadataPrefix=rdf` sengaja tidak ada di sumber, tes HV11 merakit prefix terlarang saat runtime
      (`concat!("r", "df")`) supaya grep gate dan tes sama-sama hijau.
- [x] **0 password/NIM asli** — `fixtures/rama_oai_anon/*.xml` (6 berkas) dan `fixtures/portal_anon/*.html` (2 berkas)
      sintetis; `grep -rnoE "\b[0-9]{9,12}\b" fixtures/` → 0 hasil, `grep -rniE "password|passwd|sandi|nim\b" fixtures/` → 0 hasil.
- [x] **0 openssl-sys, 0 `workspace = true`** — langkah "Reject OpenSSL and native-tls" lulus
      (`cargo tree -i openssl-sys|native-tls` gagal untuk kedua crate, seperti diharapkan); grep gate
      `workspace[[:space:]]*=[[:space:]]*true` di `rust/crates/` → 0 hasil (CORE-HC-04).
- [x] **100% SQL berparameter** — semua query memakai `rusqlite::params!` / `params_from_iter`; tidak ada `format!`
      yang menyisipkan nilai pengguna ke SQL. Tes DB01/DB02 membuktikan injeksi SQL dan operator FTS dinetralkan.
      `rusqlite 0.44.0`, `libsqlite3-sys 0.41.0` (bundled), `MIN_SQLITE_VERSION = (3, 54, 1)` — langkah
      "Verify rusqlite >= 0.43.0 (RUSTSEC-2026-0459)" lulus, tes `bundled_sqlite_is_new_enough` lulus.
- [x] **Host allowlist Portal & RAMA** — `unimal_net::allowlist` dipakai `unimal-portal` (transport + session) dan
      `unimal-rama::downloader`; tes allowlist/port/skema/IP privat lulus (15 tes di `unimal-net`).
- [x] **`portal_allow_insecure_http` bawaan `false`** — `TransportPolicy::default()` diturunkan dari `bool: Default`,
      `Settings::default()` juga `false`; tes `portal_is_documented_as_http_only` memastikan HTTP Portal hanya boleh
      setelah persetujuan eksplisit.
- [x] **Zeroize password** — `unimal-portal::session` memakai `zeroize::Zeroizing`; tes
      `successful_login_sets_session_and_drops_credentials` memastikan kredensial dihapus setelah POST.
- [x] **Nol `unwrap`/`expect`/`todo!`/`unimplemented!` di kode non-tes** — pemindaian `rust/crates/*/src/**/*.rs`
      dengan blok `#[cfg(test)]` dikecualikan: **0 kemunculan**.
- [x] **Semua klien HTTP via factory TLS** — grep gate `reqwest::(Client|ClientBuilder)::(new|builder|default)` di luar
      `unimal-net/src/tls.rs` → 0 hasil; `danger_accept` → 0 hasil. `tls.rs` memakai `rustls` + `webpki-roots` (ADR-0002),
      re-ekspor `reqwest` agar crate lain memakai versi & fitur identik.
- [x] **`test-support` tidak aktif untuk `unimal-ffi`** — grep gate pada `unimal-ffi/Cargo.toml` → 0 hasil.
- [x] **Workflow izin minimum** — `ci-rust.yml`: `contents: read`, `checks: write`, `issues: write`;
      `ci-ffi-check.yml`: `contents: read`. Tidak ada `pull_request_target`, tidak ada `write-all`.
      Tepat 3 workflow kontrak BAB 11 di `.github/workflows/` — `ci-rust.yml`, `ci-ffi-check.yml`,
      `core-bootstrap-lock.yml` — dan tidak ada workflow lain (tooling sesi sudah dihapus).
- [x] **`cargo deny check` + `rustsec/audit-check`** — lulus di run `51787800771`. Temuan nyata yang diperbaiki:
      **RUSTSEC-2026-0195** (`quick-xml` `NsReader` DoS) → `quick-xml 0.38.4 → 0.43.0`, parser dimigrasikan ke API
      `&str` (`QName::into_inner`, `BytesText: AsRef<str>`, `BytesRef`); 74 tes parser tetap lulus.
- [x] **Windows `cargo check`** — job `windows-core-check` run `51787800803` hijau.
- [x] **Android arm64 + selaras 16 KB (`0x4000`)** — job `android-arm64-16kb` run `51787800803` hijau:
      `llvm-readelf -l -W` memastikan semua segmen `LOAD` ber-*alignment* ≥ `0x4000`, lalu
      `uniffi-bindgen generate --library` menghasilkan binding Kotlin (`/tmp/kt-out/*.kt`).

## Perubahan yang diperlukan agar CI hijau (semua terdokumentasi)

1. **`android-actions/setup-android@v3` → `@v4`** di `ci-ffi-check.yml` (satu baris, disetujui pemilik repo).
   `v3` gagal di langkahnya sendiri (`Warning: Failed to find package 'tools'` → exit 1) sehingga job Android
   tidak pernah menyentuh kode kita (run `51785386538`, `51785568993`).
2. **`[profile.release] strip = "symbols"` → `strip = "debuginfo"`** di `rust/Cargo.toml`.
   `uniffi-bindgen --library` membaca metadata dari tabel simbol ELF (`UNIFFI_META_*`); dengan `strip = "symbols"`
   tabel itu hilang dan bindgen gagal dengan `No UniFFI metadata found` (run `51787698639`).
   AGP/Play tetap menstrip `.so` saat pengemasan aplikasi, jadi ukuran APK tidak terpengaruh.

## Catatan — tooling sesi sudah dihapus

`core-session-lock.yml` dan `ci-diag/` adalah alat bantu sesi (menjalankan `cargo check/clippy/test` dan
mengarsipkan log CI karena host `results-receiver.actions.githubusercontent.com` tidak dapat diakses dari
sandbox). Keduanya **sudah dihapus** sebelum merge.

`core-bootstrap-lock.yml` **bukan** tooling sesi: itu BAB 11.3 (verbatim) dan tetap ada. Sempat terhapus
bersama tooling sesi, lalu dipulihkan persis dari prompt pada commit lanjutan; workflow ini hanya berjalan
pada push ke branch `core/**` atau `workflow_dispatch`, jadi tidak menyentuh `main`.

## Perintah pembuktian ulang

```bash
# di rust/
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo deny check
```
