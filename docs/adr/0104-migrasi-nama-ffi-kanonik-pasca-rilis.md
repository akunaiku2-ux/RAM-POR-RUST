# ADR-0104: Migrasi panggilan FFI ke nama kanonik v1.2.0+ & adopsi API baru (pasca v1.0.0)

- Status: Diterima
- Tanggal: 2026-12-26
- Label: `agent:ui`
- Melengkapi: ADR-0009, ADR-0010, ADR-0011 (CORE); menutup butir "Outstanding work" laporan akhir UI

## Konteks

Rilis v1.0.0 (2026-12-26) memakai nama alias starter pada lapisan FFI Android
(`searchRama`, `redactedLogs`, `startRamaSetsSync`, `startDownloadAttachment`)
karena ekspor kanonik belum ada di FFI saat UI dibangun. CORE kemudian
menambahkan alias kanonik (ADR-0010) dan empat metode baru (ADR-0009):
`probe_portal_transport`, `portal_login_and_sync`, `portal_logout`,
`cancel_download`, plus `get_rama_statistics` (ADR-0011). Kontrak
`docs/contracts/uniffi-contract.md` menyatakan metode async yang mengembalikan
hasil menjadi `suspend` di Kotlin.

Ditemukan juga dua cacat pada paket ini:

1. `get_selector_profile_status` kini mengembalikan JSON enum serde
   (`"unverified_default"`/`"user_imported"`/`"verified"`, ADR-0010), sedangkan
   parser UI hanya mengenali nama Debug legacy (`Verified`/`UserImported`) —
   profil terverifikasi akan terbaca sebagai unverified.
2. Handler event UI pada kedua platform menandai unduhan selesai sebagai
   "Running" lagi (Android `E_DOWNLOAD_FINISHED`; Windows `DownloadFinished`),
   sehingga indikator unduh tidak pernah berhenti dari jalur event.

## Keputusan

1. Android bermigrasi penuh ke nama kanonik: `searchRamaFts`, `getRedactedLogs`,
   `syncRamaSets` (awaitable), `downloadAttachment` (awaitable, mengembalikan
   path lokal), `cancelDownload`, `probePortalTransport`, `portalLoginAndSync`,
   `portalLogout`, `getRamaStatistics`. Helper gateway `io{}` menerima blok
   `suspend` agar panggilan async UniFFI mengalir lewat pemetaan galat yang sama.
2. `SelectorStatus.fromRaw` menormalisasi (trim tanda kutip, lowercase, tanpa
   `_`) dan menerima snake_case baru maupun nama Debug legacy.
3. Unduhan dibatalkan dari UI pada kedua platform; galat `E_CANCELLED` dari
   pembatalan oleh pengguna menghapus status unduhan (kembali ke tombol unduh),
   bukan menampilkan banner galat. Event `DownloadFinished` menghapus entri
   "Running"; path lokal diambil dari hasil await / muat ulang detail.
4. Android: kartu "Login native Portal" di tab Mode Web (probe tanpa kredensial,
   login hanya bila status selektor bisa-parse, tetap lewat gerbang peringatan
   HTTP), logout Portal, dan kartu statistik katalog nyata di Beranda.
   Windows: tombol batal unduh, tombol logout Portal, statistik katalog di
   kartu arsip RAMA, serta perlakuan `E_CANCELLED` yang sama.
5. Parser transport/summary dan penormalan status selektor diuji unit JVM.

## Konsekuensi

- UI tidak lagi bergantung pada alias starter FFI; jalur lama di engine tetap
  ada untuk konsumen lain.
- Login native Portal kini berfungsi bila pemilik menyediakan profil selektor
  impor/terverifikasi; tanpa itu UI tetap jujur menampilkan Mode Web
  (`E_SELECTORS_NOT_VERIFIED` dari engine bila dipaksakan).
- Risiko tersisa tidak berubah: APK masih debug-signed sampai keystore pemilik
  tersedia; uji perangkat fisik belum dilakukan.

## Cara memverifikasi

- CI Android: unit test JVM (parser transport, status selektor, statistik),
  lint, assemble arm64 + asersi ABI tunggal.
- CI Windows: fmt, clippy, test, build release.
