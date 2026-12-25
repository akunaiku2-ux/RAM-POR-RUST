# Design System — Unimal One (AGENT-UI)

Dokumen token & prinsip visual. Sumber prompt: BAB 4 & BAB 17 `PROMPT-AGENT-UI.md`.
Status: `IMPLEMENTED` (token terpasang di Android `ui/theme` & Windows
`theme/palette.rs`); bukti visual per perangkat = `NOT VERIFIED` (uji fisik).

## Prinsip

1. **Bersih, akademik, dewasa** — hijau hutan kampus yang tenang; tanpa gradasi
   neon, tanpa blur berat, tanpa emoji sebagai ikon (vektor Material Symbols /
   glyph egui saja).
2. **Kejujuran visual** — status HTTP Portal, `parser_mode`, dan tier lampiran
   selalu diberi label teks, bukan hanya warna.
3. **Angka tabular** (`tnum`) untuk jam, SKS, IPS/IPK, tahun, ukuran berkas.
4. **Kontras WCAG AA ≥ 4.5:1** untuk teks isi; token di bawah dipilih dari pasangan
   yang memenuhi rasio tersebut (light) — verifikasi kontras per perangkat =
   tugas uji manual M6 (catat di `docs/ui-inventory.md`).

## Token warna (verbatim prompt BAB 4)

| Token | Light | Dark | AMOLED |
| :--- | :--- | :--- | :--- |
| primary | `#145C3E` | `#86D9AF` | `#86D9AF` |
| primaryContainer | `#CBEED9` | `#0F4730` | `#0F4730` |
| surface | `#F7F9F7` | `#0E1310` | `#000000` |
| surfaceContainerLowest | `#FFFFFF` | `#151B17` | `#000000` |
| surfaceContainer | `#E9EFEA` | `#19201B` | `#111613` |
| onSurface | `#181D1A` | `#E1E7E3` | `#E1E7E3` |
| onSurfaceVariant | `#434E47` | `#B9C4BC` | `#B9C4BC` |

Semantik: Full PDF/Lulus `#1B6E3A` (light) / `#74DB94` (dark); Partial/Warning
HTTP `#945800` / `#FFC166`; Bentrok/Error/Ditarik `#BA1A1A` / `#FFB4AB`;
S2/Dosen `#0A5FA8` / `#80BEFF`. Android mendukung Dynamic Color (Monet) opsional
(API 31+); default tetap hijau akademik Unimal agar identitas konsisten.

## Tipografi & spacing

- Android: skema Material 3 Expressive (`MotionScheme.expressive()` pada
  `MaterialTheme` bila tersedia di 1.5.0; fallback spring bawaan dicatat).
  Label numerik memakai `FontFeature(\"tnum\")` via `fontFeatureSettings`.
- Windows (egui): `RichText::monospace()` untuk jam/SKS/IPK/ukuran; palet sama
  dipetakan ke `egui::Visuals` (light/dark/amoled).
- Spacing: kelipatan 4dp/pt; radius kartu 16dp (M3E expressive), chip penuh.
- Target sentuh Android ≥ 48dp; fokus keyboard Windows terlihat (outline egui).

## Komponen

`SectionCard`, `FilterChip*`, `EmptyState`, `ErrorBanner` (kode stabil
`E_*` → teks lokalisasi, bukan teks exception), `SyncProgress` (wavy indicator
M3E saat sync RAMA), `HttpWarningBanner`, `TierBadge`, `BookmarkButton`.
Tidak ada navigasi ke layar kosong: setiap aksi wajib memiliki perilaku nyata
atau tampil nonaktif dengan alasan (BAB 13.4 prompt).
