# Event & Error — Unimal One

## Event (CoreEvent)

- SyncStarted { mode } — code E_SYNC_STARTED
- SyncProgress { pages, records, total_estimate } — throttle 150–250ms
- SyncBackingOff { seconds }
- SyncPaused
- SyncCompleted { records, deleted }
- SyncFailed { error_code }
- DownloadProgress { attachment_id, received, total }
- DownloadFinished { attachment_id }
- DownloadFailed { attachment_id, error_code }
- PortalSynced { snapshots }
- GradeChanged { count }
- DatabaseRecovered

Urutan: SyncStarted → SyncProgress* → (SyncBackingOff*) → SyncCompleted|SyncPaused|SyncFailed. Event terminal tidak dibuang. Event tidak memuat data pribadi.

## Error (UnimalError → code stabil)

| Varian | Code | Saran pesan UI (ID) |
| :--- | :--- | :--- |
| EngineClosed | E_ENGINE_CLOSED | Engine sudah ditutup. |
| InvalidInput | E_INVALID_INPUT | Masukan tidak valid. |
| NotFound | E_NOT_FOUND | Data tidak ditemukan. |
| SyncAlreadyRunning | E_SYNC_ALREADY_RUNNING | Sinkronisasi sudah berjalan. |
| Cancelled | E_CANCELLED | Dibatalkan. |
| Network | E_NETWORK | Gagal jaringan, coba lagi. |
| Tls | E_TLS | Gagal TLS, periksa koneksi. |
| Server | E_SERVER | Server bermasalah. |
| Protocol | E_PROTOCOL | Protokol tidak didukung. |
| Parse | E_PARSE | Gagal mengurai data. |
| Database | E_DATABASE | Gagal database. |
| StorageFull | E_STORAGE_FULL | Penyimpanan penuh. |
| TooLarge | E_TOO_LARGE | Data terlalu besar. |
| SecurityBlocked | E_SECURITY_BLOCKED | Diblokir aturan keamanan. |
| InsecureHttpNotAllowed | E_INSECURE_HTTP_NOT_ALLOWED | Koneksi tidak terenkripsi; setujui dulu. |
| InvalidCredentials | E_INVALID_CREDENTIALS | Username/password salah. |
| SessionExpired | E_SESSION_EXPIRED | Sesi berakhir, login ulang. |
| LoginCooldown | E_LOGIN_COOLDOWN | Terlalu banyak percobaan, tunggu. |
| SelectorsNotVerified | E_SELECTORS_NOT_VERIFIED | Selektor belum terverifikasi; gunakan browser. |
| LayoutChanged | E_LAYOUT_CHANGED | Tampilan Portal berubah. |
| Internal | E_INTERNAL | Kesalahan internal. |

UI tidak mengandalkan teks error untuk logika; pakai code.
