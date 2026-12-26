# Signing rilis Android — cara kerja & empat secret GitHub

APK rilis dibuat bertanda-tangan **hanya bila** secret berikut tersedia di
repo (Settings → Secrets and variables → Actions). Tanpa secret, CI memakai
APK debug sebagai fallback dan workflow lama tetap hijau.

| Secret | Isi |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | base64 satu baris dari berkas keystore (`.p12`/`.jks`) |
| `KEYSTORE_PASSWORD` | password keystore |
| `KEY_ALIAS` | alias kunci di dalam keystore |
| `KEY_PASSWORD` | password kunci |

## Alur

1. `.github/workflows/ci-android-arm64.yml` men-decode
   `ANDROID_KEYSTORE_BASE64` menjadi `/tmp/release.jks` dan menyetel env
   `RELEASE_STORE_FILE` / `RELEASE_STORE_PASSWORD` / `RELEASE_KEY_ALIAS` /
   `RELEASE_KEY_PASSWORD`.
2. `app-android/app/build.gradle.kts` hanya membuat `signingConfigs.release`
   bila berkas keystore ada; build type release memakainya. Tanpa itu,
   release bersifat unsigned dan workflow memilih `assembleDebug`.
3. Workflow rilis (`release.yml`) mewarisi secret (`secrets: inherit`),
   sehingga APK yang diterbitkan bertanda-tangan keystore yang sama.

## Aturan keras

- **Berkas keystore dan password tidak pernah di-commit ke Git.** `.gitignore`
  menutup `*.p12`, `*.jks`, `*.keystore`, `keystore-base64.txt`, dan
  `KEYSTORE-SECRETS.txt`. Satu-satunya tempat kredensial hidup adalah
  GitHub Secrets dan backup pribadi pemilik.
- **Backup wajib.** Keystore yang hilang = tidak dapat menerbitkan update
  dengan signing yang sama; pengguna harus uninstall lalu install versi baru.
  Simpan salinan terenkripsi di luar GitHub (USB/password manager).
- Verifikasi signing APK: `apksigner verify --print-certs app-release.apk`
  dan cocokkan fingerprint SHA-256 dengan keystore pemilik.

Keystore pertama repo ini dibuat 2026-12-26 atas permintaan pemilik (lihat
ADR terkait bila ada); nilai kredensialnya hanya tertulis di file lokal
pemilik, tidak di dokumentasi ini.
