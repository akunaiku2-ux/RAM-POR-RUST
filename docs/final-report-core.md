# Laporan Akhir AGENT-CORE

- **Tag:** `core-ready-v1.0.0` → `990f17253a0ff7c537123108956a6800dab73b4f` (`990f172`)
- **Toolchain:** Rust `1.100.1` (`rust/rust-toolchain.toml`), resolusi dependensi dari `rust/Cargo.lock` yang di-commit
- **CI:** `ci-rust` run `51791633315` dan `ci-ffi-check` run `51791633464` — keduanya `success` pada SHA yang di-tag
  (`990f172`); PR #8 memakai run `51791406902` / `51791406919` (juga hijau).
- **Tes:** 212 lulus / 212 total, diabaikan: 0
- **16 KB:** semua segmen `LOAD` ber-*alignment* `0x4000` (bukti `llvm-readelf -l -W`)

```text
LOAD 0x000000 0x0000000000000000 0x0000000000000000 0x3500e8 0x3500e8 R   0x4000
LOAD 0x350100 0x0000000000354100 0x0000000000354100 0x36ff50 0x36ff50 R E 0x4000
LOAD 0x6c0050 0x00000000006c8050 0x00000000006c8050 0x090ca0 0x090fb0 RW  0x4000
LOAD 0x750d00 0x000000000075cd00 0x000000000075cd00 0x006a08 0x007790 RW  0x4000
16KB alignments OK: ['0x4000', '0x4000', '0x4000', '0x4000']
```

- **Windows:** `cargo check --target x86_64-pc-windows-msvc -p unimal-core --locked` **lulus**; `cargo test --target x86_64-pc-windows-msvc -p unimal-rama -p unimal-db --locked` **lulus**
- **Performa terukur:** DB-06 — 10.000 record sintetis, insert berkelompok (chunk 500) < 120 s; **p95 latensi pencarian = 2.992 µs** (~3,0 ms) dari 200 sampel; asersi batas 2.000.000 µs

## Selesai

- **M0** — Riset Agent Skills, `AGENTS-CORE.md`, `AGENTS.md`, `.gitignore`, `README.md`, `NOTICE-CORE.md`,
  `docs/rama-schema.md`, `docs/portal-mapping.md`, ADR-0001..0004, 3 dokumen kontrak, scaffold 9 crate,
  3 workflow BAB 11 verbatim, tag `core-contract-v0.1.0`.
- **M1** — `unimal-model`, `unimal-db` (skema STRICT + FTS5, migrasi ber-checksum), `unimal-rama`
  (setspec, sanitasi, parser `uketd_dc`/`oai_dc`, klien OAI, harvester sopan, downloader + LRU, eksportir
  RIS/BibTeX/CSV, ringkasan pembimbing). Matriks `SS`/`PA`/`HV`/`DL`/`EX`/`DB` lulus.
- **M2** — `unimal-portal` (transport HTTPS-first + allowlist + consent, sesi + zeroize, profil selektor
  pluggable, parser + snapshot) dan `unimal-academic` (IPS/IPK, what-if, retake, bentrok jadwal, diff KHS).
  Matriks `PT`/`AC` lulus.
- **M3** — `unimal-core` (`UnimalEngine`, event bus, katalog error, `RingLogger` + redaktor, `self_check`
  11 butir) dan `unimal-ffi` (UniFFI 0.32.2 proc-macro, 40+ metode JSON, `copy_attachment_to_fd`,
  `export_records_to_fd`, `catch_panic`), `uniffi-bindgen` lokal. Matriks `LG`/`FF` lulus, binding Kotlin
  terbentuk di CI, 16 KB terbukti, nol stub.
- **M4** — Tidak ada Issue `handoff:ui-to-core` saat audit (2026-12-25); dicatat di Status Board dan
  rekomendasi lintas agen diterbitkan sebagai Issue `handoff:core-to-ui`.
- **M5** — `docs/security.md` ditulis ulang: 14 ancaman (T-01..T-14) dengan mitigasi + bukti + sisa risiko,
  checklist 13.3 lengkap, 6 temuan audit (4 diperbaiki, 2 diterima & didokumentasikan).
- **M6** — Tag `core-ready-v1.0.0`, Status Board diperbarui, laporan ini.

## Belum diverifikasi

- **Sync langsung ke RAMA pada perangkat nyata.** Semua tes jaringan memakai mock lokal; harvester belum
  pernah dijalankan terhadap `https://rama.unimal.ac.id/cgi/oai2` dari perangkat Android/Windows sungguhan.
  Bukti tidak langsung: fixture XML disusun dari ground-truth BAB 4.1 dan parser menanganinya.
- **Selektor Portal (status: `UnverifiedDefault`).** HTML Portal Unimal belum pernah dilihat agent; profil
  bawaan sengaja kosong dan menolak mem-parse (`SelectorsNotVerified`). Uji akhir memerlukan sampel HTML
  tersensor dari pengguna.
- **`.so` hasil CI belum dimuat di perangkat Android fisik** (16 KB alignment & binding Kotlin sudah
  dibuktikan secara statis di runner).

## Keterbatasan diketahui

1. Database lokal **tidak dienkripsi** pada v1.0 (sandbox OS + `purge_portal_data` sebagai mitigasi).
2. Zeroize password bersifat best-effort: salinan di runtime Kotlin, pustaka HTTP, dan buffer TLS berada
   di luar kendali core.
3. Tanpa certificate pinning; akar kepercayaan `webpki-roots` hanya terbarui lewat rilis aplikasi.
4. Portal Unimal HTTP-only; core menolak secara bawaan dan hanya mengizinkan lewat persetujuan eksplisit.
5. Profil selektor Portal belum terverifikasi terhadap HTML nyata.
6. `cargo-fuzz` tidak dijalankan (BAB 12.4 menyebutnya opsional, bukan gate).

## Keputusan penting (tautan ADR)

| ADR | Isi | Alasan singkat |
| :--- | :--- | :--- |
| `docs/adr/0001-brand.md` | Brand "Unimal One", `applicationId` `id.ac.unimal.one` | Identitas rilis |
| `docs/adr/0002-tls.md` | Satu factory TLS (`rustls` + `webpki-roots`, provider `ring`) | Tanpa OpenSSL; Android bebas CMake |
| `docs/adr/0003-skema-dan-pencarian.md` | SQLite STRICT + FTS5, token berkutip | Anti-injeksi, deterministik |
| `docs/adr/0004-model-portal.md` | Portal HTTP-first + profil selektor pluggable, bawaan kosong | Kejujuran data (CORE-HC-07) |
| `docs/adr/0005-quick-xml-0.43.md` | Naik `quick-xml` 0.38.4 → 0.43.0 | RUSTSEC-2026-0195 (DoS alokasi) |
| `docs/adr/0006-strip-debuginfo.md` | `[profile.release] strip = "debuginfo"` | `uniffi-bindgen --library` perlu symtab |
| `docs/adr/0007-setup-android-v4.md` | Pin `android-actions/setup-android@v4` | v3 gagal total; gate 16 KB tak pernah jalan |
| `docs/adr/0008-database-tidak-dienkripsi.md` | Database lokal tidak dienkripsi pada v1.0 | Lingkup kunci/pemulihan belum ada; didokumentasikan terbuka |

## Yang dibutuhkan dari user

1. **Sampel HTML Portal tersensor** (dashboard, KRS, KHS, jadwal, transkrip) untuk memverifikasi
   `portal_selectors.toml` → status `Verified`. Tanpa itu Portal tetap `UnverifiedDefault` (jujur, bukan bug).
2. **Izin uji perangkat nyata**: satu sesi sinkron RAMA + login Portal di perangkat kampus (Wi-Fi kampus
   sering memblokir endpoint OAI; sediakan hotspot alternatif).
3. **Keputusan produk**: apakah v1.1 perlu enkripsi database (SQLCipher/`rusqlite` + passphrase perangkat)?
   Saat ini didokumentasikan sebagai keterbatasan, bukan cacat tersembunyi.

## Catatan untuk AGENT-UI

- Pakai kontrak di `docs/contracts/` pada tag `core-ready-v1.0.0`; tidak ada perubahan API sejak
  `core-contract-v0.1.0` kecuali penambahan.
- Wajib: kecualikan `unimal.sqlite3` (+ `-wal`, `-shm`) dari backup otomatis Android.
- Jangan menyimpan password di `SharedPreferences`/`DataStore`; kirim sekali ke core lalu nol-kan.
- Tampilkan peringatan eksplisit sebelum `portal_allow_insecure_http = true` (risiko T-01 di Wi-Fi publik).
- `.so` yang dipakai `uniffi-bindgen` harus mempertahankan symtab (`strip = "debuginfo"`); AGP menstrip
  sendiri saat pengemasan APK.
- Event yang perlu ditangani UI: `E_SYNC_STARTED/PROGRESS/BACKING_OFF/COMPLETED/FAILED/PAUSED`,
  `E_DOWNLOAD_*`, `E_PORTAL_SYNCED`, `E_GRADE_CHANGED` (lihat `docs/contracts/events-and-errors.md`).
