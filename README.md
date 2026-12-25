# RAM-POR-RUST — Unimal One (Pure-Rust Engine)

Serverless Academic Companion Engine untuk Universitas Malikussaleh (Unimal):
RAMA OAI-PMH 2.0 `uketd_dc` + Portal Akademik pluggable + Kalkulator IPK/Jadwal.

- **100% Pure Rust Core**, zero backend, zero OpenSSL, zero credential proxy.
- **Android** `arm64-v8a` Hybrid APK via `unimal-ffi` UniFFI 0.32.2 (16 KB aligned).
- **Windows** `x86_64-pc-windows-msvc` Portable GUI 100% Pure Rust in-process `unimal-core`, ZERO JVM/WebView2.

Aplikasi pendamping tidak resmi, tidak berafiliasi dengan Universitas Malikussaleh.

## Struktur

- `rust/` — workspace Rust (9 crates + bindgen), explicit versions, NO `workspace = true`.
- `docs/prompts/PROMPT-AGENT-CORE.md` — Master Prompt AGENT-CORE (verbatim).
- `docs/contracts/` — Single Source of Truth API (tag `core-contract-v0.1.0`).
- `docs/adr/` — Architecture Decision Records.
- `fixtures/` — data anonim tersensor (sintetis).
- `.github/workflows/` — CI 100% remote (nol kompilasi lokal).

## Build

100% GitHub Actions. Tidak ada build lokal. Lihat `AGENTS-CORE.md`.

Lisensi: Apache-2.0.
