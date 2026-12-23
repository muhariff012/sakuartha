// Parser struk belanja Indonesia — fungsi murni, tanpa DOM/jaringan.
// Dipakai ScanStrukSheet setelah OCR; hasil SELALU ditampilkan sebagai form
// yang bisa diedit pengguna sebelum disimpan, jadi parser boleh keliru:
// tugasnya memberi tebakan terbaik, bukan kebenaran final.
//
// Uang = bilangan bulat rupiah (sama seperti lib/format.js).

export const RECEIPT_MAX_BYTES = 10 * 1024 * 1024; // 10 MB
export const RECEIPT_TYPES = ['image/jpeg', 'image/png', 'image/webp'];

/** Validasi berkas gambar struk. Murni: terima {type,size,name} (File juga cocok). */
export function validateReceiptFile(file) {
  if (!file || typeof file.size !== 'number') return { ok: false, error: 'Berkas tidak terbaca. Coba pilih gambar lain.' };
  if (file.size <= 0) return { ok: false, error: 'Berkas kosong. Coba pilih gambar lain.' };
  if (file.size > RECEIPT_MAX_BYTES) {
    return { ok: false, error: `Gambar terlalu besar (${(file.size / 1048576).toFixed(1)} MB). Maksimal 10 MB — coba foto ulang dengan resolusi lebih kecil.` };
  }
  const type = String(file.type || '').toLowerCase();
  const name = String(file.name || '').toLowerCase();
  const extOk = /\.(jpe?g|png|webp)$/.test(name);
  if (type && !RECEIPT_TYPES.includes(type) && !extOk) {
    if (/heic|heif/.test(type) || /\.(heic|heif)$/.test(name)) {
      return { ok: false, error: 'Format HEIC belum didukung. Ubah pengaturan kamera ke JPEG, atau pilih gambar JPG/PNG/WebP.' };
    }
    return { ok: false, error: 'Format gambar belum didukung. Pilih gambar JPG, PNG, atau WebP.' };
  }
  if (!type && !extOk) return { ok: false, error: 'Format gambar belum didukung. Pilih gambar JPG, PNG, atau WebP.' };
  return { ok: true, error: '' };
}

// --- Uang -----------------------------------------------------------------

// OCR sering menukar huruf yang mirip angka di dalam nominal: 47.5O0, l83.000, 5S.000.
const OCR_DIGIT = { O: '0', o: '0', Q: '0', l: '1', I: '1', '|': '1', Z: '2', S: '5', B: '8', G: '6' };
function fixOcrDigits(s) {
  return s.replace(/[OoQlI|ZS BG]/g, (c) => OCR_DIGIT[c] ?? c).replace(/\s/g, '');
}

/**
 * Ubah token nominal Indonesia menjadi bilangan bulat rupiah, atau null.
 * Contoh: "47.500" -> 47500, "Rp47.500,-" -> 47500, "1.250.000,00" -> 1250000,
 * "47500" -> 47500, "-5.000" -> -5000, "47,50" -> 48 (sen dibulatkan).
 */
export function parseMoneyToken(raw) {
  if (raw == null) return null;
  let s = String(raw).trim().replace(/rp\.?/gi, '').replace(/,-\s*$/, '').trim();
  if (!s) return null;
  let neg = false;
  if (/^\(.*\)$/.test(s)) { neg = true; s = s.slice(1, -1); }
  if (s.startsWith('-')) { neg = true; s = s.slice(1); }
  s = fixOcrDigits(s);
  if (!/^[\d.,]+$/.test(s) || !/\d/.test(s)) return null;

  let value = null;
  // Ribuan dengan pemisah titik/koma: 47.500 / 1.250.000 / 47,500 (+ desimal ,00/.00)
  let m = s.match(/^(\d{1,3}(?:[.,]\d{3})+)(?:[.,](\d{1,2}))?$/);
  if (m) value = Number(m[1].replace(/[.,]/g, '')) + (m[2] ? Number('0.' + m[2]) : 0);
  // Desimal saja: 47500,50 / 47.50
  else if ((m = s.match(/^(\d+)[.,](\d{1,2})$/))) value = Number(m[1]) + Number('0.' + m[2]);
  else if (/^\d+$/.test(s)) value = Number(s);
  if (value == null || !Number.isFinite(value)) return null;
  const rounded = Math.round(value);
  return neg ? -rounded : rounded;
}

// Token nominal di dalam baris: boleh diawali Rp, boleh mengandung huruf mirip angka (OCR).
// Lookaround menolak potongan tanggal/telepon (22/12/2026, 0274-123456) sebagai nominal.
const MONEY_RE = /(?<![\d/])(?:rp\.?\s*)?-?\(?\d[\dOoQlI|ZSBG]*(?:[.,][\dOoQlI|ZSBG]{2,3})+(?:[.,]\d{1,2})?\)?(?:\s*,-)?(?![/\d])|(?<![\d/-])(?:rp\.?\s*)-?\d{4,}(?:\s*,-)?(?![/\d-])/gi;

/** Semua nominal "meyakinkan" di satu baris: [{value, text, index}]. */
export function moneyInLine(line) {
  const out = [];
  for (const m of String(line).matchAll(MONEY_RE)) {
    const value = parseMoneyToken(m[0]);
    if (value != null) out.push({ value, text: m[0], index: m.index });
  }
  return out;
}

// --- Tanggal ----------------------------------------------------------------

const MONTHS = {
  jan: 1, januari: 1, january: 1, feb: 2, februari: 2, february: 2,
  mar: 3, maret: 3, march: 3, apr: 4, april: 4, mei: 5, may: 5,
  jun: 6, juni: 6, june: 6, jul: 7, juli: 7, july: 7,
  agu: 8, ags: 8, agustus: 8, aug: 8, august: 8,
  sep: 9, sept: 9, september: 9, okt: 10, oktober: 10, oct: 10, october: 10,
  nov: 11, november: 11, des: 12, desember: 12, dec: 12, december: 12,
};

function isoDate(y, mo, d) {
  if (y < 100) y += 2000;
  if (y < 2000 || y > 2100 || mo < 1 || mo > 12 || d < 1 || d > 31) return null;
  const dt = new Date(Date.UTC(y, mo - 1, d));
  if (dt.getUTCFullYear() !== y || dt.getUTCMonth() !== mo - 1 || dt.getUTCDate() !== d) return null;
  const pad = (n) => String(n).padStart(2, '0');
  return `${y}-${pad(mo)}-${pad(d)}`;
}

/** Tanggal pertama yang valid di teks struk -> 'YYYY-MM-DD' atau null. Format ID: hari/bulan/tahun. */
export function parseReceiptDate(text) {
  const t = String(text || '');
  let m = t.match(/\b(\d{4})-(\d{1,2})-(\d{1,2})\b/);
  if (m) { const iso = isoDate(+m[1], +m[2], +m[3]); if (iso) return iso; }

  // 22/12/2026, 22-12-26, 22.12.2026 (juga dengan jam sesudahnya)
  for (const mm of t.matchAll(/\b(\d{1,2})[/.-](\d{1,2})[/.-](\d{2,4})\b/g)) {
    let [, a, b, y] = mm; a = +a; b = +b; y = +y;
    // Format Indonesia hari/bulan; bila mustahil, anggap bulan/hari (struk asing/OCR).
    const iso = a > 12 && b <= 12 ? isoDate(y, b, a) : b > 12 && a <= 12 ? isoDate(y, a, b) : isoDate(y, b, a);
    if (iso) return iso;
  }
  // 22 Desember 2026 / 22 Des 26
  const monthAlt = Object.keys(MONTHS).sort((x, y) => y.length - x.length).join('|');
  m = t.match(new RegExp(`\\b(\\d{1,2})[\\s-]+(${monthAlt})\\.?[\\s-]+(\\d{2,4})\\b`, 'i'));
  if (m) { const iso = isoDate(+m[3], MONTHS[m[2].toLowerCase()], +m[1]); if (iso) return iso; }
  // Desember 22, 2026
  m = t.match(new RegExp(`\\b(${monthAlt})\\.?\\s+(\\d{1,2}),?\\s+(\\d{4})\\b`, 'i'));
  if (m) { const iso = isoDate(+m[3], MONTHS[m[1].toLowerCase()], +m[2]); if (iso) return iso; }
  return null;
}

// --- Klasifikasi baris --------------------------------------------------------

// Urutan penting: KEMBALI/TUNAI/SUBTOTAL diperiksa sebelum TOTAL,
// supaya "SUBTOTAL" dan uang kembalian tidak pernah dianggap total belanja.
const LINE_KINDS = [
  ['change', /\b(KEMBALIAN|KEMBALI|CHANGE)\b/],
  ['subtotal', /\bSUB\s*-?\s*TOTAL\b/],
  ['discount', /\b(DISKON|POTONGAN|HEMAT|VOUCHER|PROMO)\b/],
  ['tax', /\b(PPN|PAJAK|PB\s?1|TAX)\b/],
  ['rounding', /\bPEMBULATAN\b/],
  ['total', /\b(GRAND\s*TOTAL|TOTAL\s*(BAYAR|BELANJA|HARGA|PEMBAYARAN|TAGIHAN|AKHIR)|JUMLAH\s*(BAYAR|TOTAL|TAGIHAN)|TAGIHAN|TOTAL)\b/],
  ['paid', /\b(TUNAI|CASH|DEBIT|KREDIT|KARTU|QRIS|E-?MONEY|OVO|DANA|GOPAY|TRANSFER|PEMBAYARAN|BAYAR)\b/],
];
const NOT_TOTAL = /\b(TOTAL\s*(ITEM|QTY|PCS|DISKON|HEMAT|PPN|PAJAK)|ITEM\s*TOTAL)\b/;

function classifyLine(upper) {
  if (NOT_TOTAL.test(upper)) return /\b(DISKON|HEMAT)\b/.test(upper) ? 'discount' : 'ignore';
  for (const [kind, re] of LINE_KINDS) if (re.test(upper)) return kind;
  return null;
}

// Peringkat total: "TOTAL BAYAR"/"GRAND TOTAL" mengalahkan "TOTAL" polos,
// yang mengalahkan "BAYAR" polos (sering berarti uang yang diserahkan).
function totalRank(upper) {
  if (/\b(GRAND\s*TOTAL|TOTAL\s*(BAYAR|PEMBAYARAN|TAGIHAN|AKHIR)|JUMLAH\s*(BAYAR|TAGIHAN)|TAGIHAN)\b/.test(upper)) return 3;
  if (/\b(TOTAL|JUMLAH)\b/.test(upper)) return 2;
  return 1;
}

const HEADER_SKIP = /\b(JL\.?|JALAN|TELP|TELEPON|HP|WA|KASIR|NO\.?\s*(STRUK|TRANSAKSI|NOTA|URUT)|STRUK|RECEIPT|SELAMAT DATANG|TERIMA KASIH|NPWP|CABANG|OUTLET)\b/i;

function titleCase(s) {
  return s.toLowerCase().replace(/(^|[\s'’-])(\p{L})/gu, (_, p, c) => p + c.toUpperCase());
}

function parseStore(lines) {
  for (const line of lines.slice(0, 7)) {
    const s = line.trim();
    if (s.length < 3) continue;
    if (/^[-=_*.\s]+$/.test(s)) continue; // garis pemisah
    if (HEADER_SKIP.test(s)) continue;
    if (parseReceiptDate(s)) continue;
    if (moneyInLine(s).length) continue;
    const letters = (s.match(/\p{L}/gu) || []).length;
    if (letters < 3 || letters / s.length < 0.5) continue; // kebanyakan angka/simbol
    if (/^\d/.test(s)) continue; // alamat/nomor
    const clean = s.replace(/\s+/g, ' ').replace(/[,;:]+$/, '');
    return clean === clean.toUpperCase() ? titleCase(clean) : clean;
  }
  return null;
}

// --- Item ---------------------------------------------------------------------

const ITEM_SKIP = /\b(KASIR|TELP|TELEPON|NPWP|STRUK|RECEIPT|SELAMAT|TERIMA KASIH|HARGA SATUAN|NAMA BARANG|QTY|JUMLAH HARGA)\b/i;

function cleanItemName(s) {
  return s
    .replace(/^\d{5,}\s+/, '') // kode barcode di depan nama
    .replace(/^\d{1,3}[.)]\s*/, '') // nomor urut "1. Beras"
    .replace(/[-–—:=]+$/, '')
    .replace(/\s+/g, ' ')
    .trim();
}

function parseItems(lines, summaryStart) {
  const items = [];
  let pendingName = null; // nama item di baris sendiri, qty/harga di baris berikut (gaya minimarket)
  const limit = summaryStart === -1 ? lines.length : summaryStart;

  for (let i = 0; i < limit; i++) {
    const line = lines[i].trim();
    if (!line || /^[-=_*.\s]+$/.test(line)) { pendingName = null; continue; }
    const upper = line.toUpperCase();
    if (classifyLine(upper)) { pendingName = null; continue; }
    if (HEADER_SKIP.test(line) || ITEM_SKIP.test(line)) { pendingName = null; continue; }
    if (parseReceiptDate(line) && moneyInLine(line).length === 0) { pendingName = null; continue; }

    // "2 x 27.500 55.000" / "2 @ 27.500 = 55.000" (boleh tanpa nama di baris yang sama)
    let m = line.match(/^(.*?)\s*(\d{1,3})\s*[xX@]\s*(.+)$/);
    if (m) {
      const money = moneyInLine(m[3]);
      const unit = money[0]?.value ?? null;
      const total = money.length > 1 ? money[money.length - 1].value : (unit != null ? unit * Number(m[2]) : null);
      const name = cleanItemName(m[1]) || pendingName;
      if (name && total != null && total > 0) {
        items.push({ name, qty: Number(m[2]), price: unit, total });
        pendingName = null;
        continue;
      }
    }

    const money = moneyInLine(line);
    if (money.length) {
      const last = money[money.length - 1];
      const name = cleanItemName(line.slice(0, last.index));
      // "BERAS 2 137.000": angka kecil sebelum nominal = qty.
      const qm = name.match(/^(.*\D)\s+(\d{1,2})$/);
      if (name && /\p{L}/u.test(name) && last.value > 0 && last.value <= 100_000_000) {
        if (qm && cleanItemName(qm[1])) {
          const qty = Number(qm[2]);
          items.push({ name: cleanItemName(qm[1]), qty, price: qty ? Math.round(last.value / qty) : null, total: last.value });
        } else {
          items.push({ name, qty: 1, price: last.value, total: last.value });
        }
        pendingName = null;
        continue;
      }
      pendingName = null;
      continue;
    }

    // Baris nama saja: simpan sebagai calon, dipakai bila baris berikut qty x harga.
    const name = cleanItemName(line);
    pendingName = name && /\p{L}/u.test(name) && !/^\d/.test(name) ? name : null;
  }
  return items;
}

/** Ringkasan item satu baris per item, untuk textarea yang bisa diedit. */
export function formatItemsSummary(items) {
  return (items || [])
    .map((it) => {
      const qty = it.qty && it.qty !== 1 ? ` ${it.qty}×` : '';
      const price = it.total != null ? ` — Rp${new Intl.NumberFormat('id-ID').format(it.total)}` : '';
      return `${it.name}${qty}${price}`;
    })
    .join('\n');
}

// --- Parser utama ---------------------------------------------------------------

/**
 * Parse teks mentah OCR struk.
 * @returns {{store:string|null, date:string|null, total:number|null, totalSource:string|null,
 *   subtotal:number|null, tax:number|null, discount:number|null, paid:number|null,
 *   change:number|null, items:Array<{name:string,qty:number,price:number|null,total:number}>,
 *   rawText:string}}
 */
export function parseReceipt(rawText) {
  const raw = String(rawText || '');
  const lines = raw.split(/\r?\n/).map((l) => l.replace(/\s+$/g, ''));
  const found = { subtotal: null, tax: null, discount: null, paid: null, change: null };
  let total = null, totalSource = null, bestRank = 0, summaryStart = -1;

  lines.forEach((line, i) => {
    const upper = line.toUpperCase();
    const kind = classifyLine(upper);
    if (!kind || kind === 'ignore' || kind === 'rounding') return;
    const money = moneyInLine(line);
    if (!money.length) return; // mis. "HARGA SUDAH TERMASUK PPN" tanpa nominal
    if (summaryStart === -1 && ['subtotal', 'total', 'paid', 'change'].includes(kind)) summaryStart = i;
    const value = money[money.length - 1].value;
    if (kind === 'total') {
      const rank = totalRank(upper);
      if (rank >= bestRank && value > 0) { total = value; bestRank = rank; totalSource = 'keyword'; }
    } else if (kind === 'paid' && /\bBAYAR\b/.test(upper) && !/\b(TUNAI|CASH|DEBIT|KARTU|QRIS|TRANSFER|PEMBAYARAN)\b/.test(upper)) {
      // "BAYAR 200.000" polos: calon total peringkat rendah, sekaligus uang diserahkan.
      if (found.paid == null) found.paid = value;
      if (bestRank < 1 && value > 0) { total = value; bestRank = 1; totalSource = 'keyword'; }
    } else if (kind === 'discount') {
      found.discount = Math.abs(value);
    } else if (found[kind] == null) {
      found[kind] = value;
    }
  });

  // "BAYAR" polos yang kalah dari TOTAL sejati berarti uang yang diserahkan.
  const items = parseItems(lines, summaryStart);

  if (total == null && found.subtotal != null) {
    total = found.subtotal - (found.discount || 0) + (found.tax || 0);
    totalSource = 'computed';
  }
  if (total == null && items.length) {
    total = items.reduce((sum, it) => sum + (it.total || 0), 0) || null;
    if (total) totalSource = 'items';
  }
  if (total == null) {
    // Jalan terakhir: nominal terbesar di luar baris tunai/kembalian.
    let best = null;
    for (const line of lines) {
      const kind = classifyLine(line.toUpperCase());
      if (kind === 'paid' || kind === 'change') continue;
      for (const m of moneyInLine(line)) if (m.value > 0 && (best == null || m.value > best)) best = m.value;
    }
    if (best != null) { total = best; totalSource = 'largest'; }
  }
  if (total != null && total <= 0) { total = null; totalSource = null; }

  return {
    store: parseStore(lines),
    date: parseReceiptDate(raw),
    total, totalSource,
    subtotal: found.subtotal, tax: found.tax, discount: found.discount,
    paid: found.paid, change: found.change,
    items, rawText: raw,
  };
}
