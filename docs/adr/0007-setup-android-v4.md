# ADR-0007: Pin `android-actions/setup-android@v4`
- Status: Diterima (disetujui pemilik repo, 2026-12-25)
- Tanggal: 2026-12-25
## Konteks
`BAB 11.2` memakai `android-actions/setup-android@v3`. Pada runner saat ini action itu gagal di langkahnya
sendiri: `Warning: Failed to find package 'tools'` → `Process completed with exit code 1` (11 detik),
sebelum `sdkmanager ndk`, `cargo ndk`, atau build apa pun berjalan. Paket `tools` sudah dihapus dari
kanal SDK manager. Akibatnya gate "Android arm64 + 16 KB" tidak pernah benar-benar dieksekusi.
## Opsi yang dipertimbangkan
- Biarkan `@v3` dan tandai gate Android "tidak dapat dijalankan" (ditolak pemilik repo: kehilangan jaminan).
- Memasang NDK manual tanpa action (ditolak: menyimpang lebih jauh dari BAB 11).
- **`@v4` (dipilih)**: rilis resmi terbaru action tersebut (v4.0.4, 2026-09-17).
## Keputusan
Satu baris berubah: `android-actions/setup-android@v3` → `@v4`. Sisanya verbatim BAB 11.2.
## Konsekuensi (positif, negatif, risiko)
Positif: NDK 27.2 terpasang, build arm64 + verifikasi alignment + binding Kotlin benar-benar berjalan.
Negatif: menyimpang satu baris dari teks prompt (didokumentasikan di sini + `docs/core-audit.md`).
Risiko: action pihak ketiga tetap risiko rantai pasok (T-13) — pin mayor, bukan SHA.
## Cara memverifikasi
Run `ci-ffi-check` `51787800803` (dan sesudahnya) hijau pada kedua job.
