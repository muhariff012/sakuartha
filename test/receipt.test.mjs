// Unit test parser struk: node --test test/receipt.test.mjs  (atau npm run test:receipt)
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  parseReceipt, parseMoneyToken, parseReceiptDate, moneyInLine,
  validateReceiptFile, formatItemsSummary, RECEIPT_MAX_BYTES,
} from '../src/lib/receiptParser.js';
import { mapOcrProgress } from '../src/lib/receiptOcr.js';

const MINIMARKET = `TOKO BERKAH SEJAHTERA
Jl. Merdeka No. 12, Yogyakarta
Telp. 0274-123456
22/12/2026 14:32
Kasir: Sari
--------------------------------
Beras Premium 5kg        68.500
Minyak Goreng 2L         42.000
Telur Ayam 1kg
  2 x 27.500             55.000
Gula Pasir 1kg           17.500
--------------------------------
SUBTOTAL                183.000
DISKON                   -5.000
TOTAL                   178.000
TUNAI                   200.000
KEMBALI                  22.000
Terima kasih`;

test('minimarket: toko, tanggal, total bukan tunai/kembalian', () => {
  const r = parseReceipt(MINIMARKET);
  assert.equal(r.store, 'Toko Berkah Sejahtera');
  assert.equal(r.date, '2026-12-22');
  assert.equal(r.total, 178000);
  assert.equal(r.totalSource, 'keyword');
  assert.equal(r.subtotal, 183000);
  assert.equal(r.discount, 5000);
  assert.equal(r.paid, 200000);
  assert.equal(r.change, 22000);
});

test('minimarket: item terbaca termasuk pola nama lalu qty x harga', () => {
  const r = parseReceipt(MINIMARKET);
  assert.deepEqual(r.items.map((i) => [i.name, i.qty, i.total]), [
    ['Beras Premium 5kg', 1, 68500],
    ['Minyak Goreng 2L', 1, 42000],
    ['Telur Ayam 1kg', 2, 55000],
    ['Gula Pasir 1kg', 1, 17500],
  ]);
});

test('TOTAL BAYAR mengalahkan TOTAL dan BAYAR polos = uang diserahkan', () => {
  const r = parseReceipt(`WARUNG MAKAN SEDERHANA
22-12-2026
Nasi Ayam          25.000
Es Teh              5.000
TOTAL              30.000
TOTAL BAYAR        30.000
BAYAR              50.000
KEMBALIAN          20.000`);
  assert.equal(r.total, 30000);
  assert.equal(r.paid, 50000);
  assert.equal(r.change, 20000);
  assert.equal(r.date, '2026-12-22');
});

test('subtotal tidak pernah jadi total; PPN dan diskon terpisah', () => {
  const r = parseReceipt(`APOTEK SEHAT
Paracetamol         15.000
Vitamin C           35.000
SUB TOTAL           50.000
PPN 11%              5.500
DISKON              -2.500
GRAND TOTAL         53.000
DEBIT               53.000`);
  assert.equal(r.subtotal, 50000);
  assert.equal(r.tax, 5500);
  assert.equal(r.discount, 2500);
  assert.equal(r.total, 53000);
  assert.equal(r.paid, 53000);
});

test('tanpa baris total: dihitung dari subtotal - diskon + pajak', () => {
  const r = parseReceipt(`TOKO ATK
Buku Tulis          12.000
SUBTOTAL            12.000
DISKON              -2.000`);
  assert.equal(r.total, 10000);
  assert.equal(r.totalSource, 'computed');
});

test('tanpa total/subtotal: jumlah item; tanpa item: nominal terbesar', () => {
  const a = parseReceipt(`KEDAI KOPI\nKopi Susu 18.000\nRoti Bakar 15.000`);
  assert.equal(a.total, 33000);
  assert.equal(a.totalSource, 'items');
  const b = parseReceipt(`BENGKEL MOTOR\nBiaya servis Rp150.000`);
  assert.equal(b.total, 150000);
});

test('TOTAL ITEM/QTY dan baris PPN tanpa nominal diabaikan', () => {
  const r = parseReceipt(`TOKO BUAH
Apel 1kg            40.000
TOTAL ITEM               3
Harga sudah termasuk PPN
TOTAL               40.000
TUNAI               40.000`);
  assert.equal(r.total, 40000);
  assert.equal(r.tax, null);
});

test('format Rp, koma ribuan, sen, dan OCR huruf mirip angka', () => {
  assert.equal(parseMoneyToken('Rp47.500,-'), 47500);
  assert.equal(parseMoneyToken('1.250.000,00'), 1250000);
  assert.equal(parseMoneyToken('47,500'), 47500);
  assert.equal(parseMoneyToken('47500'), 47500);
  assert.equal(parseMoneyToken('-5.000'), -5000);
  assert.equal(parseMoneyToken('(5.000)'), -5000);
  assert.equal(parseMoneyToken('47.5O0'), 47500);
  assert.equal(parseMoneyToken('l83.000'), 183000);
  assert.equal(parseMoneyToken('bukan angka'), null);
  const r = parseReceipt(`TOKO KELONTONG\nSusu UHT 1L  Rp18.500\nTOTAL Rp18.500`);
  assert.equal(r.total, 18500);
});

test('tanggal format Indonesia beragam', () => {
  assert.equal(parseReceiptDate('22/12/2026 14:32'), '2026-12-22');
  assert.equal(parseReceiptDate('22-12-26'), '2026-12-22');
  assert.equal(parseReceiptDate('3.1.2026'), '2026-01-03');
  assert.equal(parseReceiptDate('22 Desember 2026'), '2026-12-22');
  assert.equal(parseReceiptDate('5 Agu 2026'), '2026-08-05');
  assert.equal(parseReceiptDate('2026-12-22'), '2026-12-22');
  assert.equal(parseReceiptDate('31/02/2026'), null); // tanggal mustahil
  assert.equal(parseReceiptDate('tidak ada tanggal'), null);
});

test('nominal di baris tanggal/telepon tidak dianggap uang', () => {
  assert.deepEqual(moneyInLine('22/12/2026 14:32'), []);
  assert.deepEqual(moneyInLine('Telp. 0274-123456').map((m) => m.value), []);
});

test('item: kode barcode, nomor urut, qty kolom, @ harga satuan', () => {
  const r = parseReceipt(`SWALAYAN MAJU
8991234567890 BERAS 5KG   68.500
1. Minyak Goreng          42.000
Susu UHT 2                37.000
Kopi Sachet 3 @ 2.000      6.000
TOTAL                    153.500`);
  assert.deepEqual(r.items.map((i) => [i.name, i.qty, i.total]), [
    ['BERAS 5KG', 1, 68500],
    ['Minyak Goreng', 1, 42000],
    ['Susu UHT', 2, 37000],
    ['Kopi Sachet', 3, 6000],
  ]);
});

test('teks kosong/acak: semua null, tidak melempar', () => {
  for (const t of ['', '   \n\n', '%%% ###', null, undefined]) {
    const r = parseReceipt(t);
    assert.equal(r.total, null);
    assert.deepEqual(r.items, []);
  }
});

test('nama toko melewati alamat dan baris kasir', () => {
  const r = parseReceipt(`Jl. Sudirman No. 88\nKasir: Budi\nRUMAH MAKAN PADANG\nRendang 28.000\nTOTAL 28.000`);
  assert.equal(r.store, 'Rumah Makan Padang');
});

test('validateReceiptFile: tipe dan batas 10MB', () => {
  assert.equal(validateReceiptFile({ type: 'image/jpeg', size: 1000, name: 'a.jpg' }).ok, true);
  assert.equal(validateReceiptFile({ type: 'image/webp', size: RECEIPT_MAX_BYTES, name: 'a.webp' }).ok, true);
  assert.equal(validateReceiptFile({ type: '', size: 1000, name: 'struk.PNG' }).ok, true);
  assert.equal(validateReceiptFile({ type: 'image/jpeg', size: RECEIPT_MAX_BYTES + 1, name: 'a.jpg' }).ok, false);
  assert.match(validateReceiptFile({ type: 'image/heic', size: 1000, name: 'a.heic' }).error, /HEIC/);
  assert.equal(validateReceiptFile({ type: 'application/pdf', size: 1000, name: 'a.pdf' }).ok, false);
  assert.equal(validateReceiptFile(null).ok, false);
});

test('formatItemsSummary', () => {
  assert.equal(
    formatItemsSummary([{ name: 'Telur', qty: 2, total: 55000 }, { name: 'Gula', qty: 1, total: 17500 }]),
    'Telur 2× — Rp55.000\nGula — Rp17.500',
  );
});

test('mapOcrProgress: tahap OCR jadi persen keseluruhan berbahasa Indonesia', () => {
  assert.deepEqual(mapOcrProgress('loading tesseract core', 0), { label: 'Menyiapkan mesin OCR…', percent: 0 });
  assert.equal(mapOcrProgress('loading language traineddata', 1).percent, 45);
  assert.equal(mapOcrProgress('recognizing text', 0.5).percent, 75);
  assert.equal(mapOcrProgress('recognizing text', 1).percent, 100);
  assert.equal(mapOcrProgress('tahap-asing', 2).percent, 100); // dijepit 0-100
});
