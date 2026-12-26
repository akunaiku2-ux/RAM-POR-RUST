# ADR-0101: Pengerasan WebView Portal Android & transport HTTP jujur

- Status: Diterima
- Tanggal: 2026-12-25
- Label: `agent:ui`

## Konteks

Android membutuhkan fallback "Mode Web" untuk Portal Akademik karena
`portal_selectors.toml` bawaan masih `verified=false` (ADR-0004 AGENT-CORE;
parser native mengembalikan `SelectorsNotVerified`). Portal terverifikasi masih
menggunakan `http://portal.unimal.ac.id` polos, sedangkan RAMA wajib HTTPS
(UI-HC-06/07/11). WebView adalah permukaan serangan; pengerasan wajib eksplisit.

## Keputusan

1. **Cleartext domain-scoped** — `network_security_config.xml` verbatim prompt:
   `base-config cleartextTrafficPermitted=false`; satu-satunya domain-config
   `portal.unimal.ac.id` (`includeSubdomains=false`). `usesCleartextTraffic=true`
   global dilarang dan ditegakkan CI (`ci-android-arm64.yml`).
2. **Allowlist host** `*.unimal.ac.id` (fungsi murni `isAllowedCampusUrl` yang
   diuji unit): navigasi di luar allowlist diarahkan ke Custom Tab/browser
   eksternal via `ACTION_VIEW`; tidak pernah dimuat di WebView.
3. **Pengaturan aman**: `allowFileAccess=false`, `allowContentAccess=false`
   kecuali saat file chooser unggah RAMA aktif, JavaScript hanya pada host
   allowlist, **tanpa** `addJavascriptInterface` pada halaman tak dipercaya,
   `mixedContentMode=NEVER_ALLOW` untuk RAMA/HTTPS, `safeBrowsingEnabled=true`.
4. **Peringatan HTTP (UI-HC-07)**: sebelum Mode Web dibuka di atas HTTP dan
   sebelum izin `portal_allow_insecure_http` diubah, tampilkan dialog
   eksplisit (hindari Wi-Fi publik, jangan samakan password Portal dengan
   m-banking/email). Persetujuan dicatat per sesi di `StateStore`.
5. **Tanpa kredensial di URL/log**: auto-fill opsional hanya setelah klik user,
   sumber dari Android Keystore (`KeystoreManager`, AES-GCM); password tidak
   pernah ditulis ke log/URL. Tombol "Hapus Kredensial Tersimpan" permanen.
6. **Windows**: tidak ada WebView sama sekali — Portal dibuka di browser default
   sistem (crate `open`) dengan peringatan HTTP yang sama (UI-HC-03).

## Konsekuensi

Positif: permukaan WebView minimal; perilaku tidak aman ditolak secara struktural
(CI grep) dan fungsional (uji unit allowlist + gerbang peringatan).
Negatif: login native Portal Android menunggu FFI `portal_login_and_sync`
ditambahkan CORE (handoff terpisah); sampai saat itu Mode Web adalah jalur
resmi dan UI menampilkannya secara jujur ("parser native menunggu sampel HTML
tersensor"), bukan berpura-pura native.

## Cara memverifikasi

CI Android: grep global-cleartext & allowlist domain; unit test
`CampusAllowlistTest` (host jahat ditolak, `portal.unimal.ac.id` HTTP diizinkan
hanya dengan gerbang peringatan) dan `HttpWarningGateTest`.
