# Kebijakan Keamanan

SakuArtha menyimpan data keuangan pribadi sepenuhnya di perangkat pengguna, tanpa server. Keamanan data itu prioritas utama proyek ini.

## Melaporkan celah

Gunakan tab **Security > Report a vulnerability** di repositori ini (laporan privat). Jangan membuka isu publik berisi detail celah. Sertakan langkah reproduksi dan dampaknya; kami akan menanggapi dan memperbaiki sebelum mengumumkan.

## Model keamanan singkat

- Tanpa izin internet; satu-satunya izin runtime adalah notifikasi, dan hanya diminta bila pengguna menyalakan pengingat (bawaan mati).
- Basis data SQLite di penyimpanan privat aplikasi; cadangan otomatis Google dimatikan (`allowBackup=false`).
- PIN disimpan sebagai hash PBKDF2 ber-salt dengan jeda percobaan; PIN tidak ikut berkas backup.
- Berkas backup diperiksa (format, batas ukuran, checksum) sebelum data diubah; hanya pengaturan dikenal yang boleh dipulihkan.
- Scan struk (OCR) berjalan lokal di perangkat; gambar tidak dikirim ke mana pun.
- APK rilis ditandatangani kunci pemilik dan melewati gerbang izin otomatis di CI; checksum SHA-256 dan atestasi asal-usul build disertakan di setiap rilis.

## Batasan yang diketahui

PIN adalah gerbang antarmuka, bukan enkripsi basis data. Berkas backup JSON belum terenkripsi — simpan di tempat aman.
