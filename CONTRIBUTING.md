# Berkontribusi ke SakuArtha

Terima kasih sudah mau membantu. SakuArtha adalah pencatat keuangan pribadi yang sepenuhnya offline: tanpa akun, tanpa internet, tanpa analitik. Prinsip itu tidak boleh dilanggar kontribusi apa pun.

## Aturan main

- **Tanpa jaringan**: jangan menambahkan pemanggilan API, analitik, iklan, atau dependensi yang menghubungi server. Satu-satunya izin Android yang boleh adalah notifikasi opt-in.
- **Data milik pengguna**: jangan mengubah format backup tanpa migrasi yang aman untuk backup lama.
- **Bahasa**: antarmuka dan dokumentasi pengguna memakai Bahasa Indonesia.
- **Uji**: perubahan logika data wajib disertai test di inti Rust; jalankan sebelum mengirim PR:

```bash
npm ci --ignore-scripts
npm run build
npm run test:receipt
cargo test --manifest-path src-tauri/Cargo.toml -p keuangan-core
```

## Alur

1. Buat isu dulu untuk perubahan besar, agar arahnya disepakati.
2. Fork, buat cabang, kerjakan, pastikan test hijau.
3. Kirim pull request dengan penjelasan perubahan dan cara mengujinya.

Laporan celah keamanan jangan dibuka sebagai isu publik — gunakan tab **Security > Report a vulnerability**.
