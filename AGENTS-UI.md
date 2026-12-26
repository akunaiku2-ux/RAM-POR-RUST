# AGENTS-UI — Disiplin Antarmuka Unimal One (AGENT-UI)

Sumber kebenaran: `docs/prompts/PROMPT-AGENT-UI.md` (verbatim, 3737 baris,
sha256 `867361081489923ae8c1d7739706b55b6dba0bf56712ea621ade6216e1fba396`).

1. **100% build/test di GitHub Actions** — nol kompilasi lokal/sandbox (UI-HC-01).
2. **Hanya tulis jalur AGENT-UI**: `app-android/**`, `windows/**`,
   `docs/ui-inventory.md`, `docs/design-system.md`, `docs/adr/0100-0199*.md`,
   `docs/prompts/PROMPT-AGENT-UI.md`, `AGENTS-UI.md`, `NOTICE-UI.md`,
   `.github/workflows/ci-android-arm64.yml`, `ci-windows.yml`, `release.yml`.
   Dilarang menyentuh `rust/**`, `fixtures/**`, `docs/contracts/**`, ADR 0001–0099,
   `AGENTS.md`, `AGENTS-CORE.md`, `.gitignore`, `README.md`, `NOTICE-CORE.md` (UI-HC-02).
3. **Windows 100% Pure Rust** — nol Kotlin/JVM/WebView2/Electron/Tauri/`wry`/`tao`/`slint`
   di `windows/` (UI-HC-03, UI-HC-14).
4. **Android**: Kotlin Compose Material 3 Expressive `1.5.0`, `arm64-v8a` saja,
   16 KB aligned, `useLegacyPackaging=false`. Nol import Material 2 (UI-HC-04/05).
5. **Cleartext hanya `portal.unimal.ac.id`** via `network_security_config.xml`;
   global `usesCleartextTraffic=true` dilarang; `rama.unimal.ac.id` wajib HTTPS (UI-HC-06).
6. **Peringatan HTTP jujur** sebelum login/Mode Web Portal di atas HTTP (UI-HC-07).
7. **Tanpa data mahasiswa palsu di rilis**; tanpa mock di source set release (UI-HC-08).
8. Disclaimer **"Aplikasi Tidak Resmi — Pendamping Mahasiswa Unimal"** di Onboarding & About
   (UI-HC-09). Tautan `dcterms:isReferencedBy` pada detail RAMA.
9. Kredensial opsional hanya di Android Keystore / Windows DPAPI (UI-HC-10).
10. WebView Android diperkeras: `allowFileAccess=false`, tanpa `addJavascriptInterface`
    pada host tak dipercaya, allowlist `*.unimal.ac.id` (UI-HC-11).
11. **i18n parity 100%** ID (default) == EN; nol teks hardcoded di UI (UI-HC-12).
12. Anti-AI-slop: tanpa gradasi neon, tanpa emoji pengganti ikon, `tnum` untuk angka,
    kontras WCAG AA ≥ 4.5:1 (UI-HC-13).
13. Tanpa `todo!()`/`TODO()` di rilis; tanpa `Co-Authored-By:` AI; berhenti sebelum merge
    PR branch sesi aktif — user klik Continue (UI-HC-14/15).
14. Setiap keputusan penting → ADR 0100–0199. Kebutuhan API engine → Issue
    `handoff:ui-to-core`, jangan edit `rust/**`.
15. Laporkan yang belum diverifikasi secara jujur (`NOT VERIFIED`).
