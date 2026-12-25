# Keamanan & Privasi — Unimal One

- 100% serverless: NIM/password/KRS/KHS tidak melewati server perantara.
- Database lokal TIDAK dienkripsi pada v1.0. Sarankan AGENT-UI mengecualikan database dari backup otomatis Android.
- Zeroize password best-effort: salinan di runtime Kotlin, pustaka HTTP, buffer TLS di luar kendali.
- Akar webpki-roots hanya terbarui lewat rilis aplikasi.
- Model ancaman T-01..T-14 (BAB 13.2): Wi-Fi HTTP, MITM, profil jahat, URL jahat, XML/HTML bomb, path traversal, PDF berbahaya, injeksi SQL/FTS, injeksi formula CSV, kebocoran log, perangkat hilang, rantai pasok, workflow, beban RAMA.
- Mitigasi: default tolak HTTP, verifikasi TLS penuh tanpa bypass, allowlist host, anti-SSRF, batas ukuran/kedalaman tolak DTD, sanitasi nama file, magic bytes, parameter terikat + token berkutip, awalan ' CSV, tidak mencatat + redaktor, purge_portal_data, lock+deny+audit, izin minimum, jeda sopan 1500ms + incremental.
