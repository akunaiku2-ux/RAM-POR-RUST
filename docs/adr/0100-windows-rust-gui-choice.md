# ADR-0100: Pilihan GUI Windows Pure Rust — egui (eframe)

- Status: Diterima
- Tanggal: 2026-12-25
- Label: `agent:ui`

## Konteks

Windows wajib 100% Pure Rust, nol WebView2/Kotlin/JVM/Electron/Tauri/`wry`/`tao`/`slint`
(UI-HC-03/14). Prompt memberi kebebasan memilih `iced 0.14.x` (MIT, default stabil),
`gpui 0.3.x` (Apache-2.0), atau `egui`. ADR ini mencatat evaluasi jujur ketiganya.

## Opsi yang dipertimbangkan

- **iced 0.14.x** — arsitektur Elm (state/update/view), wgpu/winit di bawah kap.
  Stabil & ergonomis, tetapi model deklaratif murni menuntut pola pesan untuk
  seluruh layar (3-pane RAMA, editor GPA multi-baris, dialog konfirmasi) dan
  telemetri event engine harus diterjemahkan menjadi `Message` tambahan.
  Risiko tambahan: API 0.14 berubah dari 0.13 (builder `application()`); tim ini
  tidak dapat memverifikasi lokal (UI-HC-01: nol build lokal).
- **gpui 0.3.x** — framework Zed. Ekosistem kaya, tetapi dukungan Windows secara
  historis tertinggal di belakang macOS/Linux dan API masih bergerak cepat
  (0.x); risiko rilis portable `x86_64-pc-windows-msvc` tidak sebanding.
- **egui + eframe 0.29** — immediate-mode: setiap frame menggambar ulang dari
  state; sangat cocok untuk 3-pane explorer + editor daftar GPA tanpa mesin
  pesan tambahan. Lisensi MIT/Apache-2.0. Backend `glow` (OpenGL) ringan untuk
  portable ZIP. Kelemahan: aksesibilitas (AccessKit via fitur `accesskit` pada
  eframe) dan `tnum` tidak diekspos langsung — diatasi dengan font monospace
  untuk angka (`format.rs` + `RichText::monospace`) dan label semantik.

## Keputusan

Dipilih **egui via eframe 0.29** (`default-features=false, features=["glow"]`),
dipin eksplisit di `windows/Cargo.toml`. Alasan: (1) kematangan & API yang
dikenal stabil lintas versi 0.29, (2) immediate-mode memangkas risiko arsitektur,
(3) nol dependensi WebView2/JVM. Konsekuensi: per-frame redraw dijaga murah
(`ctx.request_repaint_after` saat event engine masuk, bukan repaint konstan),
dan dialog native memakai crate `rfd` (bukan WebView).

## Konsekuensi (positif, negatif, risiko)

Positif: satu bahasa (Rust), engine `unimal-core` in-process tanpa FFI, CLI
`--version`/`--self-check` dapat keluar sebelum jendela GPU dibuka (wajib CI).
Negatif: tema M3E Windows adalah rekreasi token warna (bukan widget Material
resmi) — didokumentasikan di `docs/design-system.md`; paritas tetap diuji pada
level token & teks, bukan piksel. Risiko: AccessKit/eframe di Windows CI
`windows-latest` harus hijau; bila gagal, fallback plan adalah iced 0.14
dengan ADR-0100 direvisi (status Diterima → Diperbarui).

## Cara memverifikasi

`ci-windows.yml`: `cargo test`, `cargo clippy -D warnings`, build
`x86_64-pc-windows-msvc`, smoke `--version` & `--self-check` tanpa jendela.
