// OCR struk 100% di perangkat (tesseract.js + WebAssembly, bahasa ind+eng).
// Gambar TIDAK pernah dikirim ke server: worker, core WASM, dan data bahasa
// semuanya berkas lokal di public/ocr/ yang ikut ter-bundle ke aplikasi.
// Tidak ada CDN, tidak ada cache IndexedDB (cacheMethod 'none').
//
// Aset (lihat src/assets/ocr/README.md untuk asal, ukuran, dan lisensi):
//   ocr/worker.min.js                         tesseract.js 7.0.0 (Apache-2.0)
//   ocr/tesseract-core-simd-lstm.wasm.js      tesseract.js-core 7.0.0 (Apache-2.0)
//   ocr/tesseract-core-lstm.wasm.js           cadangan untuk WebView tanpa SIMD
//   ocr/ind.traineddata.gz, eng.traineddata.gz  tessdata 4.0.0_best_int (MIT)
//
// CSP yang dibutuhkan (koordinator yang mengubah tauri.conf.json):
//   script-src 'self' 'wasm-unsafe-eval';  worker-src 'self';
//   connect-src 'self' ipc: http://ipc.localhost;  img-src 'self' data: blob:

const ASSET_BASE = `${import.meta.env?.BASE_URL ?? '/'}ocr/`;

// Modul WASM terkecil yang memakai instruksi SIMD (v128) untuk deteksi dukungan.
const SIMD_PROBE = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0, 1, 5, 1, 96, 0, 1, 123, 3, 2, 1, 0, 10, 10, 1, 8, 0, 65, 0, 253, 15, 253, 98, 11]);

export function wasmSimdSupported() {
  try { return typeof WebAssembly !== 'undefined' && WebAssembly.validate(SIMD_PROBE); }
  catch { return false; }
}

// Tahap logger tesseract.js -> label Indonesia + bobot progres keseluruhan.
const STAGES = [
  ['loading tesseract core', 'Menyiapkan mesin OCR…', 0, 0.15],
  ['initializing tesseract', 'Menyiapkan mesin OCR…', 0.15, 0.2],
  ['loading language traineddata', 'Memuat bahasa Indonesia & Inggris…', 0.2, 0.45],
  ['initializing api', 'Menyiapkan mesin OCR…', 0.45, 0.5],
  ['recognizing text', 'Membaca teks struk…', 0.5, 1],
];

/** Petakan progres mentah tesseract.js ke {label, percent 0-100}. Fungsi murni. */
export function mapOcrProgress(status, progress) {
  const stage = STAGES.find(([key]) => key === status);
  if (!stage) return { label: 'Membaca struk…', percent: Math.round(Math.min(1, Math.max(0, progress || 0)) * 100) };
  const [, label, from, to] = stage;
  const p = Math.min(1, Math.max(0, progress || 0));
  return { label, percent: Math.round((from + (to - from) * p) * 100) };
}

let workerPromise = null;
let progressSink = null;

async function getWorker() {
  if (!workerPromise) {
    workerPromise = (async () => {
      // Impor dinamis: kode OCR (~63 KB) hanya dimuat saat fitur scan dibuka.
      const mod = await import('tesseract.js/dist/tesseract.esm.min.js');
      const Tesseract = mod.default ?? mod;
      const core = wasmSimdSupported()
        ? 'tesseract-core-simd-lstm.wasm.js'
        : 'tesseract-core-lstm.wasm.js';
      const worker = await Tesseract.createWorker('ind+eng', 1 /* LSTM_ONLY */, {
        workerPath: `${ASSET_BASE}worker.min.js`,
        corePath: `${ASSET_BASE}${core}`,
        langPath: ASSET_BASE.replace(/\/$/, ''),
        workerBlobURL: false, // Worker dari berkas lokal; CSP cukup worker-src 'self'
        cacheMethod: 'none', // jangan simpan traineddata ke IndexedDB
        gzip: true,
        logger: (m) => progressSink?.(mapOcrProgress(m.status, m.progress)),
      });
      // PSM 6 (satu blok teks seragam) jauh lebih baik untuk struk daripada
      // PSM 3 bawaan: kolom harga tetap sebaris dengan nama item.
      await worker.setParameters({ tessedit_pageseg_mode: '6', preserve_interword_spaces: '1' });
      return worker;
    })().catch((e) => { workerPromise = null; throw e; });
  }
  return workerPromise;
}

/** Matikan worker OCR (untuk batal / hemat memori). Scan berikutnya membuat ulang. */
export async function terminateReceiptOcr() {
  const pending = workerPromise;
  workerPromise = null;
  progressSink = null;
  if (pending) {
    try { const w = await pending; await w.terminate(); } catch { /* sudah mati */ }
  }
}

// Foto kamera sering miring karena EXIF dan terlalu besar/kecil untuk OCR.
// Normalisasi: orientasi dari EXIF, sisi terpanjang 2200px (foto kecil
// diperbesar maks 2x), grayscale. Gagal di langkah mana pun -> berkas asli.
async function preprocess(file) {
  try {
    if (typeof createImageBitmap !== 'function' || typeof document === 'undefined') return file;
    const bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' }).catch(() => createImageBitmap(file));
    const maxSide = Math.max(bitmap.width, bitmap.height);
    const scale = Math.min(2200 / maxSide, maxSide < 1100 ? 2 : 1);
    if (scale === 1 && file.type === 'image/png') { bitmap.close?.(); return file; }
    const canvas = document.createElement('canvas');
    canvas.width = Math.round(bitmap.width * scale);
    canvas.height = Math.round(bitmap.height * scale);
    const ctx = canvas.getContext('2d', { willReadFrequently: true });
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    bitmap.close?.();
    const img = ctx.getImageData(0, 0, canvas.width, canvas.height);
    const d = img.data;
    for (let i = 0; i < d.length; i += 4) {
      const gray = 0.299 * d[i] + 0.587 * d[i + 1] + 0.114 * d[i + 2];
      d[i] = d[i + 1] = d[i + 2] = gray;
    }
    ctx.putImageData(img, 0, 0);
    const blob = await new Promise((resolve) => canvas.toBlob(resolve, 'image/png'));
    return blob || file;
  } catch {
    return file;
  }
}

/**
 * Baca teks struk dari File/Blob gambar, sepenuhnya offline.
 * @param {File|Blob} file
 * @param {{onProgress?: (p:{label:string,percent:number})=>void, signal?: AbortSignal}} [opts]
 * @returns {Promise<{text:string, confidence:number}>} confidence 0-100
 * @throws Error berpesan Indonesia bila OCR gagal/dibatalkan/timeout.
 */
export async function recognizeReceipt(file, { onProgress, signal } = {}) {
  if (signal?.aborted) throw new Error('OCR dibatalkan.');
  progressSink = onProgress || null;
  onProgress?.({ label: 'Menyiapkan gambar…', percent: 2 });

  let rejectAbort;
  const abortPromise = new Promise((_, reject) => { rejectAbort = reject; });
  const onAbort = () => {
    terminateReceiptOcr();
    rejectAbort(new Error('OCR dibatalkan.'));
  };
  signal?.addEventListener('abort', onAbort, { once: true });
  const timeout = setTimeout(() => {
    terminateReceiptOcr();
    rejectAbort(new Error('OCR terlalu lama (lebih dari 3 menit) dan dihentikan. Isi form secara manual, atau coba foto yang lebih jelas.'));
  }, 180_000);

  try {
    const image = await preprocess(file);
    const worker = await Promise.race([getWorker(), abortPromise]);
    const { data } = await Promise.race([worker.recognize(image), abortPromise]);
    onProgress?.({ label: 'Selesai membaca struk.', percent: 100 });
    return { text: data.text || '', confidence: data.confidence ?? 0 };
  } catch (e) {
    if (e?.message?.startsWith('OCR ')) throw e;
    throw new Error('Struk tidak terbaca otomatis. Periksa pencahayaan dan ketajaman foto, atau isi form secara manual di bawah.');
  } finally {
    clearTimeout(timeout);
    signal?.removeEventListener('abort', onAbort);
    progressSink = null;
  }
}
