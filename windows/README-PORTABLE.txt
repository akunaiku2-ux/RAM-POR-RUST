Unimal One — Mode Portable (Windows x64, 100% Pure Rust)
==========================================================

Aplikasi pendamping mahasiswa yang TIDAK RESMI dan tidak berafiliasi dengan
Universitas Malikussaleh. Lisensi Apache-2.0. Lihat NOTICE-UI.md & NOTICE-CORE.md.

Cara pakai portable
-------------------
1. Ekstrak ZIP ini ke folder mana pun (mis. USB drive).
2. Pastikan file "portable.mode" tetap di folder yang sama dengan unimal-one.exe.
3. Jalankan unimal-one.exe. Seluruh data (basis data SQLite, cache PDF/DOCX,
   log tersensor, pengaturan UI) disimpan di subfolder "./data/" — tidak ada
   yang ditulis ke %APPDATA%.
4. Tanpa portable.mode, data disimpan di %APPDATA%\UnimalOne\data.

CLI (smoke test CI, tanpa membuka jendela)
------------------------------------------
  unimal-one.exe --version     -> mencetak versi aplikasi
  unimal-one.exe --self-check  -> menjalankan pemeriksaan mandiri engine
                                  (SQLite, FTS5, pragma) dan keluar

Peringatan keamanan Portal
--------------------------
Portal Akademik terverifikasi masih dapat menggunakan HTTP polos
(http://portal.unimal.ac.id). JANGAN login Portal dari Wi-Fi publik yang tidak
Anda kenal, dan JANGAN PERNAH menyamakan password Portal dengan password
m-banking/email. Aplikasi akan menampilkan peringatan ini sebelum login/Mode
Web di atas HTTP. RAMA (rama.unimal.ac.id) selalu HTTPS.

Kredensial & DPAPI
------------------
Kredensial Portal opsional dilindungi Windows DPAPI untuk pengguna Windows
saat ini. Di mode portable, data terenkripsi DPAPI tidak ikut berpindah ke PC
lain — aplikasi memperlakukan kegagalan dekripsi sebagai "tidak ada kredensial".

Tidak ada WebView2: tombol Portal/Mode Web membuka browser default sistem.
