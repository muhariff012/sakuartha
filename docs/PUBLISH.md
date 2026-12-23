# Dari kode ke APK yang bisa dipakai semua orang (lewat GitHub)

Seluruh langkah bisa dilakukan **dari browser**, tanpa git atau terminal (kecuali satu perintah untuk membuat kunci).

## Memakai ZIP dari saya
GitHub **tidak** mengekstrak ZIP saat diunggah lewat web. Ekstrak dulu di komputer Anda, lalu seret **isinya** (lihat langkah 1). Disediakan dua paket yang masing-masing di bawah batas 100 berkas: `unggah-1-dari-2.zip` dan `unggah-2-dari-2.zip`. Ekstrak keduanya ke folder yang sama atau terpisah, lalu seret isi tiap folder satu per satu.

## 0. Cek dulu isi folder proyek
Sebelum mengunggah, pastikan ada: `src/`, `src-tauri/` (dengan `core/`), `scripts/`, `e2e/`, `.github/workflows/`, `package.json`, `package-lock.json`, `index.html`, `vite.config.js`, `README.md`. **Jika `src/` atau `.github/` tidak ada, jangan diunggah dulu.** Jangan sertakan `node_modules`, `dist`, `target`.

## 1. Buat repositori dan unggah (drag and drop)
1. github.com > **New repository**. Nama `sakuartha`, pilih **Private** dulu. **Jangan** centang README/.gitignore/license. **Create**.
2. Di halaman repo: **uploading an existing file**. Seret **isi** folder proyek (bukan folder pembungkusnya).
3. Batas web GitHub: **100 berkas per unggahan**, 25 MB per berkas, folder kosong tidak ikut. Karena itu unggah dalam **2 gelombang**: (a) `.github`, `scripts`, `e2e`, `docs`, dan berkas di akar; (b) `src` dan `src-tauri`. Tulis pesan commit, klik **Commit changes** setiap gelombang.
4. **Folder `.github` sering tidak ikut** (dianggap tersembunyi). Macbook: Finder tekan `Cmd+Shift+.`. Windows: tampilkan item tersembunyi. Bila tetap tidak ikut: **Add file > Create new file**, ketik nama `.github/workflows/ci.yml`, tempel isinya, commit; ulangi untuk tiap workflow.

## 2. Buat kunci tanda tangan (sekali, di komputer Anda)
Android hanya memasang APK yang bertanda tangan. Kunci ini adalah identitas aplikasi.
```bash
keytool -genkeypair -v -keystore keuangan-release.jks -alias keuangan -keyalg RSA -keysize 4096 -validity 10000
```
**Cadangkan berkas `.jks` dan kata sandinya di tempat aman, di luar GitHub.** Bila hilang, pembaruan tidak bisa dipasang di atas versi lama.

## 3. Pasang rahasia
Repo > **Settings > Environments > New environment**, nama **`release`**. Aktifkan **Required reviewers** (diri Anda). Di **Environment secrets** tambahkan:

| Nama | Isi |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | isi `.jks` yang di-base64 (macOS/Linux: `base64 -w0 keuangan-release.jks`; Windows PowerShell: `[Convert]::ToBase64String([IO.File]::ReadAllBytes("keuangan-release.jks"))`) |
| `ANDROID_KEYSTORE_PASSWORD` | kata sandi keystore |
| `ANDROID_KEY_ALIAS` | `keuangan` |
| `ANDROID_KEY_PASSWORD` | kata sandi kunci |

## 4. Bangun APK
Tab **Actions > Android release > Run workflow**, isi **versi** (mis. `0.1.0`). Setujui saat diminta (reviewer). Build pertama sekitar 20 sampai 40 menit. Workflow membangun, menandatangani, **menolak APK yang meminta izin selain notifikasi** (hanya `POST_NOTIFICATIONS`, `RECEIVE_BOOT_COMPLETED`, `WAKE_LOCK` yang boleh; izin internet dan lainnya ditolak), membuat `SHA256SUMS`, lalu membuat **draf rilis**.

## 5. Terbitkan untuk semua orang
1. Repo > **Releases** > buka draf `v0.1.0`. Periksa berkas APK dan `SHA256SUMS`.
2. **Publish release**. Alamat tetap untuk dibagikan: `https://github.com/muhariff012/sakuartha/releases/latest`.
3. Bila repo masih Private, hanya orang yang Anda undang yang dapat mengunduh. Agar **semua orang** bisa: lihat langkah 6.

## 6. Jadikan repo publik (daftar periksa)
- [x] Lisensi **MIT** (`LICENSE` sudah ada di repo).
- [x] Nama, ikon, dan ID aplikasi: SakuArtha (`app.sakuartha.offline`).
- [ ] Periksa tidak ada rahasia di repo (keystore tidak boleh ada; `.gitignore` sudah menolak `*.jks`).
- [ ] **Settings > Code security**: aktifkan *Private vulnerability reporting*, *Dependabot alerts*, *Secret scanning*.
- [ ] **Settings > Branches**: lindungi `main` (wajib pull request dan CI hijau).
- [ ] **Settings > General > Danger Zone > Change visibility > Public**.

Catatan: atestasi asal-usul APK (`gh attestation verify`) hanya tersedia di repo publik.

## 7. Memperbarui versi
Ubah `version` di `package.json`, `src-tauri/tauri.conf.json`, dan `src-tauri/Cargo.toml` (ikon pensil di web GitHub), lalu ulangi langkah 4 dan 5 dengan **kunci yang sama**. Pengguna cukup memasang APK baru di atas yang lama; data tetap.

## Membuat installer Windows (.exe)
Actions > **Windows build** > Run workflow > isi versi yang sama. Hasilnya otomatis dilampirkan ke draf rilis yang sama dengan APK. Installer tidak bertanda tangan, jadi SmartScreen memperingatkan (wajar).

## Membuat paket Linux (AppImage, .deb, .rpm)
Actions > **Linux build** > Run workflow > isi versi yang sama. Hasilnya otomatis dilampirkan ke draf rilis yang sama, berupa tiga berkas x86_64 plus `SHA256SUMS-linux`:

| Berkas | Untuk siapa |
| --- | --- |
| `sakuartha-<versi>-linux-x86_64.AppImage` | semua distro Linux x86_64, tanpa instalasi (paling mudah dibagikan) |
| `sakuartha-<versi>-linux-x86_64.deb` | Ubuntu 22.04+/Debian 12+ dan turunannya (Mint, Pop!_OS, dll.) |
| `sakuartha-<versi>-linux-x86_64.rpm` | Fedora dan keluarga RPM lain |

Paket dibangun di Ubuntu 22.04 agar bisa jalan di distro yang lebih tua; jangan menaikkan versi runner di `linux-build.yml` tanpa alasan kompatibilitas. Sama seperti workflow lain, workflow ini **menolak menimpa rilis yang sudah terbit** — ia hanya menambah aset ke draf. Bila repo publik, ketiga berkas juga mendapat atestasi asal-usul build (`gh attestation verify <berkas> --repo muhariff012/sakuartha`).

### Cara pengguna menjalankan di Linux
**AppImage** (tanpa instalasi): unduh, beri izin eksekusi, jalankan.
```bash
chmod +x sakuartha-<versi>-linux-x86_64.AppImage
./sakuartha-<versi>-linux-x86_64.AppImage
```
Bila muncul galat soal FUSE (`dlopen(): error loading libfuse.so.2`), pasang FUSE 2 sekali saja — Ubuntu 22.04/Debian 12: `sudo apt install libfuse2`; Ubuntu 24.04+: `sudo apt install libfuse2t64` — atau jalankan tanpa FUSE: `./sakuartha-<versi>-linux-x86_64.AppImage --appimage-extract-and-run`.

**.deb** (terpasang seperti aplikasi biasa, muncul di menu aplikasi):
```bash
sudo apt install ./sakuartha-<versi>-linux-x86_64.deb
```
Pakai `apt install ./...` (bukan `dpkg -i`) agar dependensi sistem (WebKitGTK 4.1, GTK 3) ikut terpasang otomatis.

**.rpm**:
```bash
sudo dnf install ./sakuartha-<versi>-linux-x86_64.rpm
```

Memperbarui versi di Linux cukup memasang berkas baru di atas yang lama (AppImage: ganti berkasnya); data tetap karena tersimpan di folder data pengguna, bukan di dalam paket.

## Masalah umum
| Gejala | Penyebab dan solusi |
| --- | --- |
| Build merah | Buka run > langkah yang merah > salin log; biasanya versi SDK/NDK atau satu berkas hilang |
| "Aplikasi tidak terpasang" | tanda tangan berbeda dari versi terpasang, atau versi lebih rendah; hapus versi lama (data ikut hilang, backup dulu) |
| Play Protect memperingatkan | wajar untuk APK di luar Play Store; pilih Tetap instal |
| Gagal di HP lama | HP 32-bit tidak didukung (hanya arm64) |
| AppImage tidak mau jalan | belum `chmod +x`, atau FUSE 2 belum terpasang (lihat bagian Linux di atas); arsitektur harus x86_64 |
| .deb gagal dependensi | pasang dengan `sudo apt install ./berkas.deb`, bukan `dpkg -i`; butuh Ubuntu 22.04+/Debian 12+ (WebKitGTK 4.1) |
