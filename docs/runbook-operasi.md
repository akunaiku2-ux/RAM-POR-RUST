# Runbook Operasi — AGENT-CORE

Dokumen ini mencatat **cara** pekerjaan ini dijalankan, supaya siapa pun bisa mengulang buktinya
tanpa menebak. Semua perintah dijalankan di GitHub Actions (CORE-HC-01), tidak pernah di mesin lokal.

## 1. Rilis (tag `core-ready-vX.Y.Z`)

1. Pastikan pekerjaan ada di branch, CI PR hijau (`ci-rust` + `ci-ffi-check`), lalu merge PR.
2. Tag **commit merge** di `main` (bukan commit branch):
   ```bash
   git fetch origin main
   git tag -a core-ready-vX.Y.Z <sha-merge> -m "<ringkasan rilis>"
   git push origin refs/tags/core-ready-vX.Y.Z
   git rev-parse "core-ready-vX.Y.Z^{}"   # verifikasi tag menunjuk commit yang benar
   ```
3. PR dokumentasi kecil yang memperbarui `final-report-core.md` (Tag terbaru + run CI) dan
   `compliance-matrix.md`, lalu Status Board (Issue #1).

Semver yang dipakai: **patch** = tes/dokumentasi/perbaikan tanpa API baru, **minor** = fungsi atau
medan JSON baru (aditif), **major** = perubahan/penghapusan kontrak (belum pernah terjadi).

## 2. Verifikasi live ke RAMA (hemat permintaan)

Aturan: satu permintaan per endpoint, jeda ≥ 1500 ms, tidak pernah `metadataPrefix=rdf`
(CORE-HC-02), keluaran **hanya agregat** (CORE-HC-03).

- Probe halaman + fallback: `cargo run -p unimal-rama --example live_probe --locked`
  (`Identify`, `ListMetadataFormats`, `ListSets`, `ListRecords` `uketd_dc`, `ListRecords` `oai_dc`).
- Sinkron dua sesi: `cargo run -p unimal-core --example live_sync --locked`
  (sesi A berhenti setelah 1 halaman, engine ditutup, sesi B resume dari `resumptionToken`).

Hasil terakhir + arti setiap angka: `docs/rama-live-check.md`. Jangan menaikkan jumlah halaman tanpa
alasan kuat — server kampus dipakai bersama.

## 3. Membaca bukti CI tanpa akses log

Log job sering tidak bisa diunduh (blob storage pihak ketiga). Pola yang dipakai di repo ini:
workflow sementara yang memancarkan hasil sebagai **annotation** check-run, lalu dibaca dengan
`gh api repos/<owner>/<repo>/check-runs/<job-id>/annotations`. Annotation dibatasi ±64 KB, jadi
pancarkan ringkasan (mis. baris `test result:`), bukan seluruh log.

## 4. Pemulihan saat hal aneh terjadi

| Gejala | Tindakan |
| :--- | :--- |
| `git pull` gagal: "untracked files would be overwritten" | Branch ini di-clone dari commit awal; **jangan** `git pull`/`rebase`. Selamatkan berkas ke `/tmp`, lalu `git fetch` + `git reset --hard origin/<branch>` |
| `gh run watch` keluar dengan status 1 padahal run selesai | Verifikasi dengan `gh run view <id> --json status,conclusion`; jangan ulangi `watch` |
| `403 API rate limit exceeded` pada endpoint `actions/runs` | Limit **sekunder** (bukan kuota utama). Tunggu beberapa menit, lalu pakai endpoint lain; `gh api rate_limit` menunjukkan kuota utama |
| Gagal `fmt` di CI padahal tes hijau | Jalankan workflow sementara yang memancarkan `git diff` hasil `cargo fmt --all` sebagai annotation, terapkan manual, hapus workflow |
| `docs`-only merge tidak memicu `ci-rust` | Normal: `ci-rust` hanya memicu pada `rust/**`, `fixtures/**`, dan berkas workflow-nya |
| Workflow sempat `action_required` pada run PR | Setujui run-nya, atau buat commit baru agar run dievaluasi ulang |

## 5. Aturan kebersihan repo

- `.github/workflows/` **hanya** tiga berkas kontrak: `ci-rust.yml`, `ci-ffi-check.yml`,
  `core-bootstrap-lock.yml`. Workflow diagnostik/sesi wajib dihapus sebelum merge.
- `ci-diag/` masuk `.gitignore` dan tidak boleh ada di `main`.
- Contoh (`examples/live_probe.rs`, `examples/live_sync.rs`) **dipertahankan**: itu bukti yang bisa
  dijalankan ulang, bukan artefak.
