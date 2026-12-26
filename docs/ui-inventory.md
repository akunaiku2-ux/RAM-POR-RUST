# Inventaris UI — Unimal One (AGENT-UI)

Status per BAB 13.3 prompt. `IMPLEMENTED` = kode ada, bukti CI menyusul di PR ini.
`NOT VERIFIED` = belum ada bukti uji fisik/perangkat. Rilis v1.0.0 aktual
(`RELEASED`) memerlukan tag `v1.0.0` + `release.yml` hijau — di luar PR ini.

## Android (`app-android/`, arm64-v8a, M3E 1.5.0, UniFFI 0.32.2)

| Layar | File utama | Backend | Status |
| :--- | :--- | :--- | :--- |
| Onboarding (3 slide + pilihan sync) | `ui/screens/OnboardingScreen.kt` | `StateStore`, `UniFFIGateway.startRamaSync` | IMPLEMENTED |
| Home (kelas berikutnya, IPK, arsip RAMA, pintasan) | `ui/screens/HomeScreen.kt` | snapshots, `getRamaSyncStatus`, daftar bookmark | IMPLEMENTED |
| Portal — Jadwal/KRS/KHS/Transkrip/Mode Web | `ui/screens/PortalScreen.kt` | `getPortalCachedSnapshots`, `getSelectorProfileStatus`, WebView terkeras | IMPLEMENTED (Mode Web; parser native = data kosong jujur bila `unverified_custom`) |
| RAMA — cari/filter/bookmark/sync | `ui/screens/RamaScreen.kt` | `searchRama`, `listDepartments`, `start/pauseRamaSync`, event flow | IMPLEMENTED |
| RAMA — detail, pembimbing, lampiran, ekspor | `ui/screens/RamaDetailScreen.kt` | `getRamaRecordDetail`, `getAdvisorSummary`, ekspor FD/SAF | IMPLEMENTED |
| PDF Viewer (`PdfRenderer`) | `ui/screens/PdfViewerScreen.kt` | berkas cache dari engine | IMPLEMENTED |
| Akademik — Kalkulator IPK/Target/skip | `ui/screens/AcademicToolsScreen.kt` | `computeGpaWhatIf`, `computeTargetIps`, skenario | IMPLEMENTED |
| Akademik — Direktori & Cache Cleaner | `ui/screens/AcademicToolsScreen.kt` | `listCampusDirectory`, `getCacheBreakdown`, `clearPdfCache` | IMPLEMENTED |
| Settings (tema/bahasa/keamanan/RAMA/pengingat/logs/about) | `ui/screens/SettingsScreen.kt` | `getSettings`/`updateSetting`, `StateStore`, Keystore | IMPLEMENTED |
| WebView Portal terkeras | `ui/webview/HardenedCampusWebView.kt` | allowlist `*.unimal.ac.id` (ADR-0101) | IMPLEMENTED |

Platform: `KeystoreManager` (AES-GCM), `BiometricGate`, `DocOpener`
(FileProvider), `ClassReminderWorker` + `RamaSyncWorker` (WorkManager),
`NotificationHelper`. Cleartext hanya `portal.unimal.ac.id`
(`res/xml/network_security_config.xml`), `allowBackup=false`.

## Windows (`windows/`, Pure Rust egui, portable)

| Layar | File utama | Backend | Status |
| :--- | :--- | :--- | :--- |
| Shell sidebar + 6 nav | `src/ui/shell.rs` | navigasi state | IMPLEMENTED |
| Home | `src/ui/home.rs` | engine status/snapshot/kampus | IMPLEMENTED |
| RAMA 3-pane (filter/hasil/detail) | `src/ui/rama.rs` | `unimal-core` langsung, event bus | IMPLEMENTED |
| Portal (native bila verified + browser + import selektor + peringatan HTTP) | `src/ui/portal.rs` | `portal_login_and_sync`, probe, `open` | IMPLEMENTED |
| Tools: GPA What-If/Target/skenario, Direktori, Cache | `src/ui/tools.rs` | engine akademik | IMPLEMENTED |
| Settings: tema/ID-EN/portable/rate-limit/logs/about | `src/ui/settings.rs` | `update_setting`, DPAPI | IMPLEMENTED |
| CLI `--version`/`--self-check` | `src/main.rs` | engine `self_check` | IMPLEMENTED |
| Portable mode, tray, single-instance, DPAPI | `src/portable.rs`, `src/platform/*.rs` | Win32 via `windows-sys` | IMPLEMENTED (uji fisik NOT VERIFIED) |

## Paritas i18n

ID (default) == EN di `values/strings.xml` == `values-en/strings.xml` (Android)
dan `StrKey` exhaustive dua bahasa (Windows `state/i18n.rs`). Parity ditegakkan
CI (skrip banding kunci) + test Rust `i18n_four_parity`.

## Handoff ke AGENT-CORE (`handoff:ui-to-core`)

1. FFI belum mengekspor `probe_portal_transport` & `portal_login_and_sync`
   → Android Portal native-login belum dapat dipanggil; Mode Web yang aktif.
2. FFI `start_rama_sync`/`start_download_attachment`/`start_rama_sets_sync`
   membutuhkan tokio `Handle::try_current` pada thread pemanggil asing —
   bila benar-benar gagal dari Kotlin, error Internal muncul; UI menampilkan
   kode stabil itu apa adanya dan meminta perbaikan runtime di CORE.
3. `get_selector_profile_status` FFI mengembalikan `Debug` — UI memetakan tiga
   nama nilai yang dikenal dan memperlakukan sisanya sebagai tidak terverifikasi.

## Belum diverifikasi (jujur)

- Uji fisik: sync RAMA live di HP/PC, login Portal langsung, TalkBack/VoiceOver,
  screenshot parity, kontras terukur, tray Windows, DPAPI lintas sesi.
  Semua berstatus `NOT VERIFIED` sampai ada bukti pada issue/PR terkait.
