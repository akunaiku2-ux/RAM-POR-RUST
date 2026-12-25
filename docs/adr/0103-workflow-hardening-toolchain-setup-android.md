# ADR-0103: Hardening workflow — pin toolchain dari rust-toolchain.toml & setup-android v4

- Status: Diterima
- Tanggal: 2026-12-25
- Label: `agent:ui`
- Melengkapi: ADR-0102

## Konteks

Run pertama PR #3 gagal <15 detik pada step setup:

- `ci-windows.yml`: `dtolnay/rust-toolchain@master` tanpa input `toolchain`
  gagal (workflow verbatim BAB 10.2 tidak membaca `windows/rust-toolchain.toml`).
- `ci-android-arm64.yml`: `android-actions/setup-android@v3` gagal
  (action v3 berbasis Node 20 yang sudah deprecated; workflow CORE yang hijau
  memakai `@v4`).

Prompt BAB 34.5 mengizinkan hardening workflow selama prinsip (permission
minimal, concurrency, timeout) dipertahankan. Step 0 sesi ini mewajibkan
`windows/rust-toolchain.toml` sama persis dengan `rust/rust-toolchain.toml`
(channel 1.100.1) — workflow wajib benar-benar memakai pin tersebut, bukan
toolchain default runner.

## Keputusan

1. Kedua workflow membaca channel dari berkas toolchain yang sesuai pola
   `ci-rust.yml`/`ci-ffi-check.yml` milik CORE:
   `sed -n 's/^channel *= *"\(.*\)"/\1/p' <toolchain.toml>` → `GITHUB_OUTPUT`,
   lalu `toolchain: ${{ steps.tc.outputs.channel }}` pada `dtolnay/rust-toolchain`.
2. `setup-android` dinaikkan ke `@v4` (sama dengan `ci-ffi-check.yml` CORE).
3. Isi workflow lain tetap verbatim BAB 10; hanya step aditif ADR-0102
   (wrapper) + parity strings yang ditambahkan.

## Konsekuensi

Positif: build memakai toolchain terpin yang sama di semua platform;
setup-android modern terverifikasi hijau di workflow CORE. Negatif: deviasi
kecil dari teks verbatim — dicatat di sini dan di PR. Risiko: bila runner
mengubah perilaku `sed` (tidak mungkin secara praktis), channel menjadi
kosong dan step gagal dengan jelas, bukan diam-diam memakai versi lain.

## Cara memverifikasi

`ci-windows.yml` & `ci-android-arm64.yml` melewati step setup dan
melanjutkan ke fmt/clippy/test/build pada PR #3.
