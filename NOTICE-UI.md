# NOTICE-UI — Unimal One (AGENT-UI)

Aplikasi pendamping tidak resmi, tidak berafiliasi dengan Universitas Malikussaleh.

Lisensi: Apache-2.0 (clean-room, unofficial student companion unless formally
endorsed by UPT Puskom Unimal). Lihat `NOTICE-CORE.md` untuk atribusi engine Rust.

## Dependensi Windows (alasan satu baris)

- `eframe` / `egui` (MIT/Apache-2.0) — GUI immediate-mode Pure Rust; dipilih pada ADR-0100.
- `rfd` (MIT) — dialog berkas native Windows (simpan ekspor, impor profil selektor).
- `open` (MIT) — membuka Portal/direktori di browser default sistem (nol WebView2, UI-HC-03).
- `windows-sys` (MIT/Apache-2.0) — binding Win32: mutex single-instance, ikon tray, `ShellExecuteW`.
- `winres` (MIT) — build-script: `app.ico` + VERSIONINFO pada exe Windows.
- `image` (MIT/Apache-2.0) — dekode PNG ikon viewport (fitur `png` saja).
- `zeroize` (MIT/Apache-2.0) — membersihkan password Portal di memori setelah dipakai.
- `tokio`, `serde`, `serde_json` (MIT/Apache-2.0) — runtime async & serialisasi DTO;
  alasan lengkap di `NOTICE-CORE.md`.
- `unimal-core`, `unimal-model` (path `../rust/crates/*`, milik AGENT-CORE) — engine in-process.

Setiap dependensi baru memerlukan alasan di file ini beserta lisensinya.

## Dependensi Android (alasan satu baris)

- `androidx.compose.material3` 1.5.0 (Apache-2.0) — Material 3 Expressive (UI-HC-05).
- `androidx.compose.ui`, `foundation`, `runtime` (Apache-2.0) — fondasi Compose.
- `androidx.navigation:navigation-compose` (Apache-2.0) — navigasi 5 tab + detail.
- `androidx.lifecycle:lifecycle-viewmodel-compose` (Apache-2.0) — ViewModel Compose.
- `androidx.work:work-runtime-ktx` (Apache-2.0) — `ClassReminderWorker`/`RamaSyncWorker`.
- `androidx.biometric:biometric` (Apache-2.0) — gerbang biometrik opsional tab KHS.
- `androidx.core:core-ktx` (Apache-2.0) — utilitas inti AndroidX.
- `org.jetbrains.kotlinx:kotlinx-coroutines-android` (Apache-2.0) — threading UI/IO.
- `org.jetbrains.kotlinx:kotlinx-serialization-json` (Apache-2.0) — parse JSON DTO dari FFI.
- `net.java.dev.jna:jna` `@aar` ≥ 5.14.0 (LGPL-2.1-only **atau** Apache-2.0) —
  runtime wajib binding Kotlin UniFFI 0.32.2 (lihat `docs/contracts/uniffi-contract.md`).
- `unimal_ffi.so` + binding Kotlin UniFFI (MPL-2.0 pada mesin UniFFI; dihasilkan CI
  dari commit yang sama dengan `.so`, lihat `.github/workflows/ci-android-arm64.yml`).

Tidak ada dependensi baru yang menyalin kode GPL-3.0.
