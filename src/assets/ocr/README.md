# Aset OCR struk (offline)

Scan struk memakai **tesseract.js 7.0.0** yang berjalan sepenuhnya di perangkat
(Web Worker + WebAssembly). Gambar tidak pernah dikirim ke server; tidak ada CDN
saat runtime dan tidak ada cache IndexedDB (`cacheMethod: 'none'`).

Alternatif yang dievaluasi: PP-OCR/ONNX Runtime Web (model + runtime lebih besar,
pipeline deteksi+rekognisi harus dirakit sendiri), ML Kit (hanya Android, butuh
plugin native, desktop tidak ter-cover), sidecar Tesseract native per platform
(biner terpisah untuk Windows/Android/Linux). tesseract.js dipilih karena satu
jalur kode untuk Android WebView dan desktop, lisensi permisif, dan bahasa
Indonesia tersedia.

## Berkas di `public/ocr/` (ikut ter-bundle apa adanya)

| Berkas | Ukuran | Asal | Lisensi |
| --- | ---: | --- | --- |
| `worker.min.js` | 111.307 B | `tesseract.js@7.0.0/dist/` | Apache-2.0 |
| `tesseract-core-simd-lstm.wasm.js` | 3.899.472 B | `tesseract.js-core@7.0.0/` | Apache-2.0 |
| `tesseract-core-lstm.wasm.js` | 3.896.484 B | `tesseract.js-core@7.0.0/` (cadangan tanpa SIMD) | Apache-2.0 |
| `ind.traineddata.gz` | 1.194.182 B | `@tesseract.js-data/ind@1.0.0/4.0.0_best_int/` | MIT (tessdata) |
| `eng.traineddata.gz` | 2.952.873 B | `@tesseract.js-data/eng@1.0.0/4.0.0_best_int/` | MIT (tessdata) |
| `LICENSE-*.txt` | ±23 KB | teks lisensi Apache-2.0 + atribusi bundel worker | — |

Total ±12,0 MB tambahan pada hasil build/APK. Kode JS OCR (±62 KB) dimuat malas
(dynamic import) hanya saat sheet scan dibuka. Opsi penghematan bila ukuran
jadi masalah: buang core non-SIMD (−3,9 MB; WebView lama tanpa SIMD wasm akan
jatuh ke form manual) dan/atau data `eng` (−3,0 MB; akurasi sedikit turun).

Kenapa salinan di `public/`, bukan impor Vite `?url`: tesseract.js memuat data
bahasa dari direktori `langPath` + `<bahasa>.traineddata.gz`, dan jalur objek
`{code, data}` rusak di v7.0.0 (`initialize` memetakan `l.data`, bukan
`l.code`). Nama berkas harus dapat diprediksi.

## CSP yang dibutuhkan di `src-tauri/tauri.conf.json`

Ubah `app.security.csp` menjadi (tambahan ditandai komentar):

```
default-src 'self';
script-src 'self' 'wasm-unsafe-eval';        /* kompilasi WebAssembly di worker */
style-src 'self';
img-src 'self' data: blob:;                  /* blob: = pratinjau foto */
font-src 'self';
connect-src 'self' ipc: http://ipc.localhost; /* 'self' = fetch traineddata lokal */
worker-src 'self';                           /* Worker dari ocr/worker.min.js */
object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
```

Sudah diverifikasi di Chromium headless dengan header CSP persis di atas:
OCR berjalan, dan tidak ada permintaan jaringan keluar (hanya `/ocr/*` lokal).

## Memperbarui aset

```sh
npm install --save-exact tesseract.js@<versi> tesseract.js-core@<versi> \
  @tesseract.js-data/ind@<versi> @tesseract.js-data/eng@<versi>
cp node_modules/tesseract.js/dist/worker.min.js public/ocr/
cp node_modules/tesseract.js-core/tesseract-core-{simd-,}lstm.wasm.js public/ocr/
cp node_modules/@tesseract.js-data/ind/4.0.0_best_int/ind.traineddata.gz public/ocr/
cp node_modules/@tesseract.js-data/eng/4.0.0_best_int/eng.traineddata.gz public/ocr/
cp node_modules/tesseract.js/LICENSE.md public/ocr/LICENSE-tesseract-js.txt
cp node_modules/tesseract.js-core/LICENSE public/ocr/LICENSE-tesseract-core.txt
cp node_modules/tesseract.js/dist/worker.min.js.LICENSE.txt public/ocr/LICENSE-worker-bundled.txt
```

## Pengaturan OCR

Bahasa `ind+eng`, OEM LSTM-only, `tessedit_pageseg_mode: '6'` (blok teks
seragam — kolom harga tetap sebaris nama item; jauh lebih baik daripada PSM 3
bawaan pada struk), `preserve_interword_spaces: '1'`. Foto dinormalisasi dulu:
orientasi EXIF, sisi terpanjang 2200 px, grayscale. Lihat
`src/lib/receiptOcr.js`; parser teksnya di `src/lib/receiptParser.js`
(test: `npm run test:receipt`).
