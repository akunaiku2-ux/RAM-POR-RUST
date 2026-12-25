# ADR-0006: `[profile.release] strip = "debuginfo"` (bukan `"symbols"`)
- Status: Diterima
- Tanggal: 2026-12-25
## Konteks
Job `android-arm64-16kb` gagal di langkah bukti dengan
`No UniFFI metadata found in /tmp/jniLibs/arm64-v8a/libunimal_ffi.so`. `uniffi_bindgen` (mode `--library`)
membaca metadata dari **tabel simbol ELF** (`UNIFFI_META_*`, lihat `uniffi_bindgen/src/macro_metadata/extract.rs`).
Profile rilis memakai `strip = "symbols"`, sehingga tabel simbol hilang dari `.so`.
## Opsi yang dipertimbangkan
- Tetap `strip = "symbols"` dan mengubah workflow untuk memakai UDL (ditolak: kontrak memakai proc-macro,
  workflow verbatim BAB 11 tidak boleh diubah untuk hal ini).
- `strip = "none"` (ditolak: membawa debuginfo besar tanpa manfaat).
- **`strip = "debuginfo"` (dipilih)**: debuginfo dibuang, tabel simbol tetap ada.
## Keputusan
`strip = "debuginfo"` pada `[profile.release]`.
## Konsekuensi (positif, negatif, risiko)
Positif: `uniffi-bindgen --library` bekerja; artefak bukti 16 KB tetap kecil. Negatif: `.so` memuat nama
simbol Rust. Risiko: ukuran APK — tidak relevan karena AGP/Play menstrip `.so` saat pengemasan.
## Cara memverifikasi
CI `ci-ffi-check` langkah "Verify 16 KB alignment and generate Kotlin bindings" hijau dan
`/tmp/kt-out/*.kt` terbentuk.
