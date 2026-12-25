# ADR-0102: Gradle wrapper Android dihasilkan di CI bila jar belum ter-commit

- Status: Diterima
- Tanggal: 2026-12-25
- Label: `agent:ui`

## Konteks

Workflow verbatim prompt (`ci-android-arm64.yml`) menjalankan
`./app-android/gradlew`. `gradle-wrapper.jar` adalah artefak biner ±45 KB yang
biasanya dibuat `gradle wrapper` di mesin developer. UI-HC-01 melarang build
lokal/sandbox; sesi Arena ini juga tidak menyediakan Gradle untuk membuat jar
tersebut secara lokal, dan mengunduh jar biner dari pihak ketiga tanpa pin
checksum akan melemahkan rantai pasok.

## Keputusan

Tambahkan **satu step aditif** sebelum step "Unit tests & Lint" pada
`ci-android-arm64.yml`:

```yaml
- name: Ensure Gradle wrapper (generate in CI when jar is not committed)
  run: |
    if [ ! -f app-android/gradle/wrapper/gradle-wrapper.jar ]; then
      gradle -p app-android wrapper --gradle-version 8.14.3 --distribution-type bin
    fi
    chmod +x app-android/gradlew
```

`gradle/actions/setup-gradle` sudah memasang Gradle pada runner, jadi generasi
terjadi pada mesin CI yang sama yang kemudian membangun — tetap 100% remote
(UI-HC-01). Seluruh isi workflow lain dipertahankan verbatim dari BAB 10.1
prompt. Bila jar wrapper kemudian ter-commit, step ini menjadi no-op.

## Konsekuensi

Positif: build dapat berjalan tanpa artefak biner yang dibuat di luar CI;
reproduksi penuh tetap dari satu commit. Negatif: deviasi kecil dari teks
workflow verbatim — dicatat di sini dan di PR agar reviewer sadar. Risiko:
versi Gradle generator (8.14.3) harus kompatibel dengan AGP yang dipakai
(`gradle/libs.versions.toml`); kompatibilitas diverifikasi CI yang sama.

## Cara memverifikasi

Run `ci-android-arm64.yml` hijau pada PR ini (step wrapper + test + lint + APK).
