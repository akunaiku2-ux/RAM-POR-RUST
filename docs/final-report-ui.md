# Unimal One — AGENT-UI Final Release Report

## Release identity

- Version: 1.0.0
- Tag: v1.0.0 (dibuat pada merge commit PR #3 di `main`)
- Source commit: head PR #3 `e4e4d88` (merge commit di `main` adalah target tag)
- Release URL: https://github.com/akunaiku2-ux/RAM-POR-RUST/releases/tag/v1.0.0
- Release date: 2026-12-26

## Platform artifacts

- Android APK: `unimal-one-android-arm64` (artefak CI `unimal-one-android-arm64`, 18,5 MB pada run verifikasi)
- Android ABI: arm64-v8a saja (ditegaskan workflow: tidak ada `lib/armeabi*`/`lib/x86*`)
- Android signing status: debug CI (`debug-no-keystore-secret`) — signing release otomatis aktif hanya bila secret `ANDROID_KEYSTORE_BASE64` dkk. tersedia di repo
- Android 16 KB alignment: terverifikasi `llvm-readelf` (semua LOAD ≥ 0x4000) pada `libunimal_ffi.so`
- Windows ZIP: `unimal-one-windows-x64-portable.zip`
- Windows target: x86_64-pc-windows-msvc, portable (tanpa instalasi, data di samping exe)
- SHA256: `SHA256SUMS.txt` diterbitkan workflow release bersama APK + ZIP

## Implementation status

- Android: Material 3 Expressive (Compose), 5 tab (Beranda, Portal, RAMA, Alat, Pengaturan), onboarding, kunci biometrik opsional, WorkManager sync/reminder, notifikasi pengingat kelas, viewer PDF native, pembuka DOCX eksternal.
- Windows: egui/eframe pure Rust (glow), portable single-exe, tray, single-instance, DPAPI untuk kredensial, tanpa WebView2/Tauri/Electron.
- RAMA: pencarian FTS, filter (status/prodi/level/tahun/full-text/bookmark), detail record + lampiran (unduh, cache PDF/DOCX), bookmark, ekspor (RIS/BibTeX/CSV via FD), status sync (termasuk `E_SYNC_PAUSED` & terminal events tidak dibuang), advisor summary.
- Portal: Mode Web (WebView terharden allowlist `*.unimal.ac.id`) + status snapshot/selektor jujur (`UnverifiedDefault` ditampilkan apa adanya), gerbang peringatan HTTP polos satu sesi, purge data memanggil `purge_portal_data`, kredensial tidak disimpan di Android backup / Windows DPAPI.
- Academic tools: editor GPA (validasi baris), what-if & target IPS (label simulasi), skenario GPA tersimpan, jadwal/KRS/KHS dari snapshot, konflik & pengingat kelas, cache breakdown + pembersih aman.
- Settings: tema (terang/gelap/AMOLED/dinamis), bahasa ID/EN, jeda sync, kuota cache, izin HTTP Portal (dialog peringatan), kunci aplikasi, diagnostik (self-check, path DB, versi, log teredaksi).
- Localization: ID/EN parity ditegakkan CI (303 kunci strings Android; i18n Windows sejajar).
- Accessibility: contentDescription pada ikon interaktif, label teks pada indikator tanpa warna saja, target sentuh mengikuti pedoman M3.

## Core integration

- Contract version: FFI dari `main` (core-ready v1.2.0+; alias nama lama tetap diekspor Core)
- UniFFI version: 0.32.2 (identik di branch UI dan `main`)
- Core readiness: `start_rama_sync`/`start_download_attachment`/`sync_rama_sets` async dijalankan dengan konteks runtime yang disediakan gateway (Windows: runtime ber-`enter()`; Android: dispatcher IO + jembatan event)
- Remaining mismatch: UI masih memakai nama alias lama (`search_rama`, `redacted_logs`, dst.) yang tetap disediakan Core; UI belum memakai `probe_portal_transport`/`portal_login_and_sync` (Portal tetap Mode Web). Migrasi ke nama kanonik (`search_rama_fts`, `sync_rama_sets`, `download_attachment`, `get_redacted_logs`) adalah pekerjaan lanjutan non-blocking.

## CI evidence

- Android workflow: run `51924778394` **success** pada head `e4e4d88` (artefak `unimal-one-android-arm64`)
- Windows workflow: run `51924778414` **success** pada head yang sama (fmt, clippy, test, build, smoke `--version`, ZIP)
- Release workflow: dijalankan oleh tag `v1.0.0` (reusable CI + publish GitHub Release + SHA256SUMS) — status akhir tercatat pada halaman release
- Test summary: JVM unit tests Android (`CoreLogicTest`, 10 test: parsing SearchHit/RamaRecord, payload jadwal/KHS, allowlist, pemetaan error, formatter, validasi GPA, gerbang HTTP, builder filter) + lint Debug; Windows `cargo test` workspace + smoke test portable

## Security review

- Credential storage: Android Keystore (AES/GCM) bila pengguna menyimpan; Windows DPAPI. Password tidak pernah ke log/preference biasa.
- HTTP warning: dialog wajib sebelum `portal_allow_insecure_http = true`, sekali per sesi; status transportasi ditampilkan jujur.
- WebView allowlist: hanya `*.unimal.ac.id` http/https; tanpa JavaScript interface; file access dimatikan; mixed content dilarang; navigasi keluar ke browser eksternal.
- Windows dependency audit: murni Rust crates (tanpa WebView2/Tauri/Electron/Kotlin); toolchain dipin 1.100.1 identik Core.
- Log redaction: `get_redacted_logs` engine + tidak ada secret/NIM utuh/cookie di log UI.
- Secret audit: tidak ada credential di source; signing release hanya dari GitHub Secrets.

## Known limitations

- APK rilis CI saat ini debug-signed sampai pemilik repo menyediakan keystore release di GitHub Secrets.
- `portal_selectors.toml` masih `UnverifiedDefault` (menunggu sampel HTML Portal tersensor dari pemilik repo) — Portal native (login/sync) belum dapat diverifikasi; UI menampilkan status ini apa adanya.
- Uji fisik perangkat (Android arm64 & Windows) belum dijalankan di lingkungan CI — lihat daftar di bawah.
- Nama method FFI alias lama dipakai UI; adopsi nama kanonik Core v1.2.0+ menyusul.

## Physical test status

- Android device test: BELUM — perlu HP arm64 (16 KB page) untuk sync RAMA nyata, notifikasi, biometrik, viewer PDF.
- Windows device test: BELUM — perlu PC Windows untuk tray/DPAPI/single-instance secara fisik.
- Portal live test: BELUM — bergantung fixture HTML tersensor & kredensial uji pemilik.
- RAMA live sync: BELUM — diverifikasi jaringan nyata di perangkat.
- PDF/DOCX test: BELUM — render PDF di perangkat & intent DOCX.
- Accessibility test: BELUM — TalkBack/Narrator manual.

## Outstanding work

- Sediakan keystore release (GitHub Secrets) agar APK release ter-signture resmi.
- Sampel HTML Portal tersensor → verifikasi selektor → aktifkan jalur Portal native.
- Migrasi panggilan FFI ke nama kanonik v1.2.0+ dan adopsi `probe_portal_transport`.
- Uji fisik sesuai daftar di atas, lalu catat hasilnya sebagai amandemen laporan ini.

## Final assessment

Kedua permukaan UI (Android Compose M3E dan Windows egui pure Rust) terintegrasi langsung ke engine Rust via UniFFI/path-dependency tanpa jalur mock pada build rilis, dengan seluruh gate CI hijau pada head rilis (Android: unit test + lint + assemble + asersi ABI tunggal + 16 KB; Windows: fmt/clippy/test/build/smoke/ZIP). Keterbatasan yang tersisa bersifat eksternal dan dinyatakan jujur: penandatanganan release menunggu keystore pemilik, selektor Portal menunggu fixture, dan uji perangkat fisik menunggu perangkat. Tidak ada klaim yang melampaui bukti CI di atas.

---

## Addendum pasca-rilis (2026-12-26) — migrasi FFI kanonik selesai

Butir "Migrasi panggilan FFI ke nama kanonik v1.2.0+ dan adopsi
`probe_portal_transport`" pada daftar *Outstanding work* di atas telah
diselesaikan (ADR-0104):

- Android bermigrasi dari alias starter ke nama kanonik core v1.3.x:
  `searchRamaFts`, `getRedactedLogs`, `syncRamaSets`, `downloadAttachment`
  (awaitable), `cancelDownload`, `probePortalTransport`, `portalLoginAndSync`,
  `portalLogout`, `getRamaStatistics`.
- Parser status selektor kini membaca format JSON enum serde baru
  (`"unverified_default"`/`"user_imported"`/`"verified"`) sekaligus nama Debug
  legacy — profil terverifikasi tidak lagi berpotensi terbaca sebagai
  unverified.
- Kedua platform memperoleh pembatalan unduhan nyata (`cancel_download`);
  `E_CANCELLED` oleh pengguna mengembalikan lampiran ke tombol unduh tanpa
  banner galat. Bug indikator "mengunduh" yang tidak berhenti pada event
  selesai diperbaiki di kedua platform.
- Android: kartu login native Portal (probe transport tanpa kredensial,
  login tergated status selektor + gerbang HTTP), logout, dan kartu statistik
  katalog nyata di Beranda. Windows: tombol batal unduh, logout Portal, dan
  statistik katalog di kartu arsip.
- Tes unit JVM baru mencakup parser `PortalTransportReport`/`PortalSyncSummary`,
  status selektor, dan dekode `RamaStatistics`.

Keterbatasan tersisa tidak berubah: penandatanganan release menunggu keystore
pemilik, selektor Portal menunggu fixture HTML tersensor, dan uji perangkat
fisik menunggu perangkat.
