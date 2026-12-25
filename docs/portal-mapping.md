# Portal Akademik — Pemetaan & Panduan Sampel Tersensor

Portal: http://portal.unimal.ac.id/ (terverifikasi masih http polos pada Desember 2026; HTTPS-first probe di unimal-portal).

Fungsi di dalam Portal: KRS, KHS, Jadwal Perkuliahan, Transkrip Nilai, Pengajuan Cuti, Bimbingan Akademik. Pengajuan Cuti & Bimbingan tidak diimplementasikan sebagai parser; cukup tautan direktori.

Struktur HTML halaman dalam login belum diberikan → unimal-portal pluggable via portal_selectors.toml, default UnverifiedDefault (CORE-HC-07). DILARANG mengarang data KRS/KHS palsu di build produksi.

## Cara membuat sampel HTML tersensor (untuk user)

1. Login di browser sendiri, buka halaman (Jadwal/KRS/KHS/Transkrip), simpan sebagai HTML.
2. Ganti nama, NIM, nama dosen, tanggal lahir, alamat, email, nomor telepon dengan data palsu yang jelas (MAHASISWA CONTOH, 000000000).
3. Ganti semua nilai dan IP dengan angka karangan.
4. Hapus seluruh <script>, input tersembunyi, token CSRF, parameter URL sesi, komentar HTML.
5. Periksa ulang di editor teks sebelum mengunggah. Jangan pernah mengirim password atau cookie.

Berkas tersensor tetap diperiksa agen dengan pemindaian pola; bila masih ditemukan data pribadi, jangan di-commit. Data yang terlanjur masuk riwayat Git tidak hilang hanya dengan menghapus berkasnya.

## Status selektor

- portal_selectors.toml bawaan: verified = false (semua selektor kosong).
- Fungsi parse_* mengembalikan PortalError::SelectorsNotVerified bila verified == false dan tidak ada override user.
- Import profil user via import_selector_profile_toml(toml_str) + test_parse_local_html(kind, html_bytes) tanpa jaringan.
