# Event & Error — Unimal One

Sumber kode: `unimal-core/src/events.rs` (`CoreEvent::code`) dan `unimal-core/src/error.rs`
(`UnimalError::code`). FFI mengirim `FfiEvent { code, payload_json }`; UI **wajib** memakai `code`,
bukan teks pesan. Kontrak ini diuji: `every_event_has_unique_code_and_terminal_flag`
(kode unik, penanda terminal), `lg01`/`lg02` (log tersensor), dan `ff05` (nama method kontrak ada).

## 1. Event (`CoreEvent`)

| Code | Varian | `payload_json` | Terminal? | Catatan |
| :--- | :--- | :--- | :--- | :--- |
| `E_SYNC_STARTED` | `SyncStarted { mode }` | `{"mode":"quick_recent"\|"full"\|"incremental"}` | tidak | Awal satu putaran harvester |
| `E_SYNC_PROGRESS` | `SyncProgress { pages, records, total_estimate }` | `{"pages":N,"records":N,"total_estimate":N\|null}` | tidak | Di-throttle 150–250 ms |
| `E_SYNC_BACKING_OFF` | `SyncBackingOff { seconds }` | `{"seconds":N}` | tidak | RAMA membalas 429/5xx; harvester menunggu |
| `E_SYNC_PAUSED` | `SyncPaused` | `{}` | **ya** | Pengguna menekan pause; token & posisi tersimpan |
| `E_SYNC_COMPLETED` | `SyncCompleted { records, deleted }` | `{"records":N,"deleted":N}` | **ya** | — |
| `E_SYNC_FAILED` | `SyncFailed { error_code }` | `{"error_code":"E_*"}` | **ya** | Muat `error_code` dari tabel §2 |
| `E_DOWNLOAD_PROGRESS` | `DownloadProgress { attachment_id, received, total }` | `{"attachment_id":N,"received":N,"total":N\|null}` | tidak | Satu unduhan bisa beberapa event |
| `E_DOWNLOAD_FINISHED` | `DownloadFinished { attachment_id }` | `{"attachment_id":N}` | **ya** | Berkas final ada di cache |
| `E_DOWNLOAD_FAILED` | `DownloadFailed { attachment_id, error_code }` | `{"attachment_id":N,"error_code":"E_*"}` | **ya** | Termasuk `E_CANCELLED` saat dibatalkan |
| `E_PORTAL_SYNCED` | `PortalSynced { snapshots }` | `{"snapshots":N}` | tidak | Setelah login + parse Portal |
| `E_GRADE_CHANGED` | `GradeChanged { count }` | `{"count":N}` | tidak | Nilai berubah pada snapshot KHS terbaru |
| `E_DATABASE_RECOVERED` | `DatabaseRecovered` | `{}` | tidak | WAL/journal dipulihkan saat start |

Urutan normal sinkronisasi:
`E_SYNC_STARTED` → `E_SYNC_PROGRESS`* → (`E_SYNC_BACKING_OFF`*) → `E_SYNC_COMPLETED` | `E_SYNC_PAUSED` | `E_SYNC_FAILED`.

Aturan UI:

1. **Event terminal tidak boleh dibuang** (`is_terminal() == true`): listener harus tetap menyimpan
   status akhir walau UI sedang di latar belakang.
2. Event tidak memuat data pribadi: tidak ada NIM, nama mahasiswa, password, cookie, atau isi halaman.
3. Listener didaftarkan lewat `add_listener` (referensi lemah; dilepas saat `shutdown`).

## 2. Error (`UnimalError` → code stabil)

| Varian | Code | Dapat dicoba ulang? | Saran pesan UI (ID) |
| :--- | :--- | :--- | :--- |
| `EngineClosed` | `E_ENGINE_CLOSED` | tidak | Engine sudah ditutup; buka ulang aplikasi. |
| `InvalidInput` | `E_INVALID_INPUT` | tidak | Masukan tidak valid. |
| `NotFound` | `E_NOT_FOUND` | tidak | Data tidak ditemukan. |
| `SyncAlreadyRunning` | `E_SYNC_ALREADY_RUNNING` | tidak | Sinkronisasi sudah berjalan. |
| `Cancelled` | `E_CANCELLED` | tidak | Dibatalkan. |
| `Network` | `E_NETWORK` | **ya** | Gagal jaringan, coba lagi. |
| `Tls` | `E_TLS` | **ya** | Gagal TLS, periksa koneksi/jaringan kampus. |
| `Server` | `E_SERVER` | **ya** | Server bermasalah, coba lagi nanti. |
| `Protocol` | `E_PROTOCOL` | tidak | Protokol tidak didukung. |
| `Parse` | `E_PARSE` | **ya** | Gagal mengurai data. |
| `Database` | `E_DATABASE` | tidak | Gagal database. |
| `StorageFull` | `E_STORAGE_FULL` | tidak | Penyimpanan penuh; bersihkan cache. |
| `TooLarge` | `E_TOO_LARGE` | tidak | Data terlalu besar. |
| `SecurityBlocked` | `E_SECURITY_BLOCKED` | tidak | Diblokir aturan keamanan. |
| `InsecureHttpNotAllowed` | `E_INSECURE_HTTP_NOT_ALLOWED` | tidak | Koneksi tidak terenkripsi; setujui dulu. |
| `InvalidCredentials` | `E_INVALID_CREDENTIALS` | tidak | Username/password salah. |
| `SessionExpired` | `E_SESSION_EXPIRED` | **ya** | Sesi berakhir, login ulang. |
| `LoginCooldown` | `E_LOGIN_COOLDOWN` | **ya** | Terlalu banyak percobaan, tunggu. |
| `SelectorsNotVerified` | `E_SELECTORS_NOT_VERIFIED` | tidak | Selektor belum terverifikasi; gunakan browser / impor profil. |
| `LayoutChanged` | `E_LAYOUT_CHANGED` | tidak | Tampilan Portal berubah. |
| `Internal` | `E_INTERNAL` | tidak | Kesalahan internal. |

Aturan UI:

1. Jangan mengandalkan teks `Display` untuk logika apa pun — pakai `code`.
2. Untuk `E_NETWORK`/`E_TLS`/`E_SERVER`/`E_PARSE`/`E_SESSION_EXPIRED`/`E_LOGIN_COOLDOWN`,
   tawarkan tombol "Coba lagi" (backoff eksponensial sudah dilakukan harvester untuk sinkronisasi).
3. `E_CANCELLED` bukan kegagalan: tampilkan sebagai "dibatalkan pengguna", jangan sebagai error merah.
4. Pesan error **tidak pernah** memuat password, cookie, token, atau isi halaman (CORE-HC-20).

## 3. Pemetaan nama method kontrak → FFI

Beberapa method kontrak punya nama historis di FFI. Keduanya kini tersedia (aditif) — UI boleh memakai
nama kontrak:

| Nama kontrak | Padanan FFI lama | Catatan |
| :--- | :--- | :--- |
| `search_rama_fts` | `search_rama` | sama-sama JSON `SearchPage` |
| `sync_rama_sets` (async) | `start_rama_sets_sync` (latar) | versi async mengembalikan jumlah set |
| `download_attachment` (async) | `start_download_attachment` (latar) | versi async mengembalikan path lokal |
| `get_redacted_logs` | `redacted_logs` | — |
| `probe_portal_transport` (async) | — | JSON `PortalTransportReport` dengan `is_insecure_http` |
| `portal_login_and_sync` (async) | — | JSON `PortalSyncSummary` dengan `transport` |
| `portal_logout`, `cancel_download` | — | idempoten |
