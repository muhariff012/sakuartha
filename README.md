# SakuArtha

<p align="center"><img src="docs/logo.png" alt="Logo SakuArtha: koin emas mengintip dari saku" width="128" /></p>

**SakuArtha** — dari *saku* (dompet) dan *artha* (harta): harta yang terjaga di sakumu sendiri. Sekeluarga dengan KalaArtha.

Pencatat keuangan pribadi untuk **Android, Windows, dan Linux** yang **bekerja sepenuhnya tanpa internet**. Catat pemasukan dan pengeluaran, pindai struk belanja, lihat sisa kuota 50/30/20, kelola dompet, tujuan tabungan, dan tagihan — semua data tersimpan di perangkat Anda dan tidak dikirim ke mana pun. Tanpa akun, tanpa iklan, tanpa analitik. Satu-satunya izin yang mungkin diminta adalah **notifikasi**, dan itu pun hanya bila Anda sendiri menyalakan pengingat di Pengaturan (bawaan mati).


## Tampilan

Tampilan **Android/mobile** (navigasi bawah, satu kolom):

| Beranda & kuota 50/30/20 | Scan struk: periksa & ubah dulu | Kalender tabungan |
|---|---|---|
| ![Beranda mobile](docs/screenshot/02-beranda.png) | ![Hasil scan struk bisa diedit](docs/screenshot/scan-struk-form.png) | ![Kalender tabungan](docs/screenshot/kalender-tabungan.png) |

Tampilan **desktop/Linux** (sidebar, dua kolom, jendela lebar):

![Beranda desktop](docs/screenshot/beranda-desktop.png)

Screenshot diambil dari aplikasi yang berjalan dengan data contoh.

## Download

> **Rilis pertama sedang disiapkan.** Unduhan akan tersedia di halaman Releases setelah rilis pertama diterbitkan lewat GitHub Actions (lihat [`docs/PUBLISH.md`](docs/PUBLISH.md)).

- Android (APK): `https://github.com/muhariff012/sakuartha/releases/latest` → unduh `sakuartha-<versi>-arm64.apk`
- Windows (installer): halaman Releases yang sama → unduh `sakuartha-<versi>-windows-x64-setup.exe`
- Linux: halaman Releases yang sama → unduh `sakuartha-<versi>-linux-x86_64.AppImage` (portabel) atau `.deb`/`.rpm`
- Periksa keaslian berkas dengan `SHA256SUMS` yang ikut di setiap rilis.

## Fitur

- **Catat** pemasukan dan pengeluaran (Kebutuhan atau Keinginan) lewat satu tombol; sisa kuota tampil saat memilih, dan ada peringatan bila saldo dompet akan negatif.
- **Scan struk offline**: foto/pilih gambar struk, aplikasi membacanya di perangkat (OCR lokal, gambar tidak dikirim ke mana pun), lalu menampilkan toko, tanggal, total, dan item hasil bacaan dalam formulir yang **bisa Anda periksa dan ubah dulu** sebelum disimpan sebagai transaksi. Foto struknya ikut tersimpan sebagai **bukti struk** pada transaksi (diperkecil, bisa dilepas centangnya, dilihat/dihapus dari detail transaksi, dan ikut cadangan). Bila bacaan gagal, formulir manual tetap muncul.
- **Kuota 50/30/20**: batas Kebutuhan, Keinginan, dan Tabungan dihitung dari pemasukan bulan itu; rasio bisa diubah (total harus 100%). Kuota Tabungan terisi dari setoran ke Tujuan, dan setoran mengurangi saldo dompet sumbernya.
- **Beranda** arus kas bersih, saldo semua dompet, dan pengingat (tagihan/kuota/cadangan); **Riwayat** (cari, saring, ubah, hapus dengan Urungkan); **Wawasan/Laporan** mingguan/bulanan/tahunan (navigasi minggu/bulan/tahun; ringkasan, diagram, dan unduh Excel .xlsx mengikuti periode terpilih) dan **Riwayat** dengan saringan minggu/bulan/tahun ini.
- **Dompet** (Tunai, Bank, E-Wallet; yang disembunyikan bisa ditampilkan lagi), **Tujuan** tabungan dengan setoran dan **kalender tabungan** (tanda tanggal setoran & tenggat, ketuk tanggal untuk melihat/menambah setoran), **Tagihan** bulanan — menandai lunas sekaligus mencatat pengeluarannya, **Kalkulator** biasa dan dana darurat.
- **Notifikasi lokal opsional** (bawaan mati): pengingat tagihan jatuh tempo, kuota hampir habis, dan cadangan berkala, tanpa internet. Izin notifikasi hanya diminta saat Anda menyalakannya di Pengaturan; pengingat juga selalu tampil di Beranda.
- **Bantuan konsep** di dalam aplikasi menjelaskan kuota, Kebutuhan vs Keinginan, tabungan/tujuan, dan cadangan/PIN.
- **Transfer antar dompet** (bukan pemasukan/pengeluaran, kuota tidak berubah), **transaksi berulang** harian/mingguan/bulanan dengan konfirmasi dulu sebelum dicatat, **kategori buatan sendiri + anggaran per kategori**, dan **foto lampiran** transaksi terkompresi lokal.
- **Diagram garis** pemasukan vs pengeluaran di Laporan, **ayam celengan** beranimasi di tabungan, dan **unduh Excel** (.xlsx) rapi berisi Ringkasan, Transaksi, dan Per Bulan.
- **Cadangkan dan pulihkan** ke berkas JSON milik Anda, opsional **terenkripsi kata sandi** (cadangan lama tanpa enkripsi tetap bisa dipulihkan), termasuk cadangan darurat di perangkat, dengan pemeriksaan sebelum data diubah.
- **Tampilan berbeda per perangkat**: Android/mobile memakai navigasi bawah satu kolom; desktop/Linux memakai sidebar dan dua kolom (shortcut Ctrl+K untuk Catat). Perpindahan layar beranimasi halus dan menghormati pengaturan kurangi gerak.
- **Profil**: ganti foto profil (kamera/galeri, terkompresi lokal, ikut cadangan), nama (sapaan Beranda ikut berubah), dan **motivasi / visi misi keuangan** yang tampil di Profil dan ringkas di Beranda.
- **Reset data** di Pengaturan dengan peringatan dua tahap: ditawari unduh backup dan laporan Excel dulu, lalu konfirmasi paham (centang + ketik RESET) sebelum semua data dihapus dan aplikasi kembali ke layar awal (tema dipertahankan).
- **Kunci PIN** opsional (4–6 angka, jeda coba berulang), tema Putih/Hitam/ikut sistem.

## Cara pakai singkat

1. Buka aplikasi, ikuti pengenalan konsep 50/30/20, isi nama, dompet dan saldo awal, lalu tentukan rasio kuota (bawaan 50/30/20).
2. Catat pemasukan pertama lewat tombol **Catat** agar kuota bulan ini terhitung.
3. Setiap pengeluaran, ketuk **Catat**, isi jumlah, pilih **Kebutuhan** atau **Keinginan**, lalu **Simpan**.
4. Buat tujuan tabungan dan tagihan di **Rencana**; setoran tujuan mengurangi saldo dompet sumber dan mengisi kuota Tabungan. Pengeluaran juga bisa dicatat lewat **Scan struk** di Beranda.
5. Berkala buat cadangan di **Lainnya > Cadangkan dan pulihkan**, simpan berkasnya di tempat aman. Tanpa internet tidak ada sinkronisasi: berkas cadangan adalah satu-satunya salinan data Anda.

## Pasang di HP (setelah rilis tersedia)

Hanya untuk HP Android **64-bit ARM** (hampir semua HP sejak 2017), Android 7.0 ke atas.

1. Unduh APK dari halaman Releases di atas ke HP.
2. Saat diminta, izinkan **Pasang aplikasi tidak dikenal** untuk aplikasi yang Anda pakai mengunduh (Chrome/File).
3. Ketuk berkas APK lalu **Instal**. Bila Play Protect memperingatkan, pilih **Tetap instal** (aplikasi ini belum ada di Play Store).
4. Periksa: Info aplikasi > Izin — notifikasi harus berstatus tidak diizinkan selama Anda belum menyalakan pengingat di Pengaturan.

Memeriksa keaslian APK (disarankan):

```bash
sha256sum -c SHA256SUMS                                  # cocokkan checksum
gh attestation verify sakuartha-*-arm64.apk --repo muhariff012/sakuartha   # asal-usul build
```

### Windows (.exe)

Unduh installer dari halaman Releases dan jalankan. Installer **tidak bertanda tangan**, jadi Windows SmartScreen akan memperingatkan: pilih **Info lebih lanjut > Tetap jalankan**. Periksa checksum dengan `SHA256SUMS-windows` (PowerShell: `Get-FileHash <berkas>`). Di desktop tampilannya memakai sidebar dan dua kolom.

### Linux (AppImage / .deb / .rpm)

Unduh dari halaman Releases. AppImage: `chmod +x sakuartha-<versi>-linux-x86_64.AppImage` lalu jalankan (perlu FUSE2; bila tidak ada, jalankan dengan `--appimage-extract-and-run`). Debian/Ubuntu: `sudo apt install ./sakuartha-<versi>-linux-x86_64.deb`. Fedora: `sudo dnf install ./sakuartha-<versi>-linux-x86_64.rpm`.

## Privasi dan keamanan

| Hal | Kenyataannya |
| --- | --- |
| Izin Android | Tanpa internet, lokasi, kontak, atau penyimpanan. Kamera hanya lewat pemilih foto sistem saat Anda scan struk (tanpa izin kamera). **Notifikasi**: izin hanya diminta bila Anda menyalakan pengingat di Pengaturan; bawaan mati. Manifest juga memuat `RECEIVE_BOOT_COMPLETED` dan `WAKE_LOCK` (izin normal, tanpa prompt) agar pengingat terjadwal pulih setelah HP restart |
| Jaringan | Tidak ada; tanpa analitik, iklan, atau akun |
| Data | Basis data SQLite di penyimpanan privat aplikasi |
| Cadangan otomatis Google | Dimatikan (`allowBackup=false`); cadangan hanya lewat berkas yang Anda simpan sendiri |
| Layar | Tangkapan layar dan pratinjau aplikasi terbaru diblokir pada versi rilis |
| Berkas backup | Diperiksa (format, jumlah baris, checksum SHA-256) sebelum apa pun diubah; PIN tidak ikut backup |
| PIN | Disimpan sebagai hash PBKDF2 ber-salt, percobaan salah diberi jeda bertambah |

**Batasan yang perlu Anda tahu:** PIN hanya menahan orang di sekitar Anda, **bukan enkripsi**; HP yang di-root atau diakses secara forensik dapat membaca basis data. Berkas backup berbentuk JSON **tidak terenkripsi** — siapa pun yang memegang berkasnya bisa membaca isinya, jadi simpan di tempat aman. Tanpa internet berarti **tanpa sinkronisasi**: data hilang bila aplikasi dihapus atau HP rusak, jadi buat backup berkala.

## Membangun sendiri

Prasyarat: Node 22, Rust stable, JDK 21, Android SDK + NDK. Cara termudah: biarkan GitHub Actions membangunnya (lihat [`docs/PUBLISH.md`](docs/PUBLISH.md)).

```bash
npm ci --ignore-scripts
npm run build                                   # frontend
cargo test --manifest-path src-tauri/Cargo.toml -p keuangan-core   # uji inti data (SQLite sungguhan)
npm run tauri android init && python3 scripts/harden-android.py
npm run tauri android build -- --apk --target aarch64
```

## Struktur

```
src/            frontend Svelte (CSS murni, font dan ikon tertanam lokal)
src-tauri/      aplikasi Tauri v2
  core/         seluruh logika data (SQLite), tanpa Tauri dan tanpa jaringan
scripts/        pengerasan Android, pemeriksa izin/APK, pembuat keystore
docs/           panduan publish dan screenshot README
```

## Yang masih kurang

Jujur saja, ini yang belum ada / belum beres:

- **Rilis pertama sedang disiapkan**: halaman Releases akan terisi setelah build pertama diterbitkan.
- **Folder `e2e/` tidak ikut dalam paket sumber ini**, padahal `npm run e2e` dan panduan publish menyebutnya. Uji inti Rust (22 test) dan build frontend lulus, tetapi uji end-to-end UI belum bisa dijalankan dari paket ini.
- **Backup tanpa enkripsi** tetap tersedia sebagai pilihan; aktifkan enkripsi kata sandi bila berkasnya disimpan di tempat yang bisa diakses orang lain. Lupa kata sandi berarti cadangan terenkripsi tidak bisa dipulihkan.
- **Scan struk** membaca struk cetak yang jelas paling baik; struk pudar/berkerut bisa salah baca — karena itu hasilnya selalu bisa diperiksa dan diubah sebelum disimpan. Mesin OCR lokal menambah ukuran aplikasi sekitar 12 MB.
- **Notifikasi** terkirim saat aplikasi dibuka/difokuskan dan lewat sistem bila izin diberikan; penjadwalan persis saat aplikasi tertutup lama belum dijamin di semua HP.
- Belum ada sinkronisasi antar-perangkat (memang disengaja: tanpa internet), kategori pengeluaran bebas, dan mata uang selain Rupiah.

## Melaporkan masalah keamanan

Gunakan tab **Security > Report a vulnerability** di repositori ini (laporan privat) setelah repo publik dibuat. Jangan membuka isu publik berisi detail celah.

## Lisensi

Proyek ini berlisensi **MIT** (lihat berkas `LICENSE`). Komponen pihak ketiga: font **Inter** (SIL OFL 1.1) dan ikon **Lucide** (ISC), berkas lisensinya ikut di repositori.
