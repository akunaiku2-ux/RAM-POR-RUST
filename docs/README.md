# Indeks Dokumentasi — Unimal One (AGENT-CORE)

Semua bukti di dokumen ini berasal dari GitHub Actions (CORE-HC-01: tidak ada build lokal).
Status rilis terakhir ada di `final-report-core.md` dan Issue #1 (Status Board).

| Dokumen | Isi | Kapan dibaca |
| :--- | :--- | :--- |
| `final-report-core.md` | Laporan Akhir format 14.6: tag, SHA, run CI, 223 tes, yang belum terverifikasi | **Mulai dari sini** |
| `compliance-matrix.md` | Matriks `CORE-HC-01..20`, BAB 12/13.3/14/15 + bukti per butir | Saat audit kepatuhan |
| `core-audit.md` | Riwayat putaran kerja: run ID, temuan, perbaikan | Saat menelusuri "kapan/kenapa berubah" |
| `security.md` | Model ancaman, self-audit BAB 13, batasan yang diterima | Sebelum rilis / review keamanan |
| `contracts/core-api-spec.md` | Kontrak API untuk AGENT-UI (signature, hasil, error) | Saat integrasi UI |
| `contracts/events-and-errors.md` | 12 event + 21 kode error, penanda terminal, urutan normal | Saat memasang listener |
| `contracts/uniffi-contract.md` | Aturan binding UniFFI 0.32.2 (FD, JSON, async) | Saat membangun `.so`/Kotlin |
| `rama-schema.md` | Skema `uketd_dc` yang benar-benar dipakai parser | Saat menyentuh parser |
| `rama-live-check.md` | Hasil probe & sinkron **nyata** ke `rama.unimal.ac.id` (agregat saja) | Saat ingin bukti live |
| `portal-mapping.md` | Rencana pemetaan Portal + status `UnverifiedDefault` | Saat menyiapkan fixture Portal |
| `adr/` | ADR 0001–0011 (format 15.1) | Saat mempertanyakan keputusan |
| `runbook-operasi.md` | Prosedur rilis, verifikasi live, dan pemulihan | Saat mengoperasikan repo ini |
| `prompts/PROMPT-AGENT-CORE.md` | Master prompt verbatim (2313 baris) — sumber kebenaran | Saat ragu soal lingkup |
