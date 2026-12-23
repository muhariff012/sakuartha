// Wawasan lokal: skor kesehatan keuangan + kalimat wawasan dari data sendiri.
// Semua dihitung di perangkat, tanpa AI/server. Fungsi murni agar bisa diuji.
//
// Skor 0-100 dari empat bagian yang mudah dijelaskan ke pemula:
// - Arus kas (40): pemasukan vs pengeluaran periode ini.
// - Tabungan (30): setoran tujuan dibanding target kuota Tabungan.
// - Kuota (20): Kebutuhan & Keinginan tidak melewati kuotanya.
// - Tagihan (10): tagihan bulan ini yang sudah lunas.
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));

export function healthScore({ income = 0, expense = 0, saved = 0, saveTarget = 0, needOver = 0, wantOver = 0, billsTotal = 0, billsPaid = 0 } = {}) {
  if (income <= 0 && expense <= 0) return null; // belum ada data, jangan mengarang skor
  // Arus kas: surplus >=20% pemasukan = penuh; defisit 20% = nol.
  const margin = income > 0 ? (income - expense) / income : -1;
  const arus = clamp(((margin + 0.2) / 0.4) * 40, 0, 40);
  // Tabungan: setoran mencapai target kuota = penuh.
  const tabungan = saveTarget > 0 ? clamp((saved / saveTarget) * 30, 0, 30) : (saved > 0 ? 30 : 0);
  // Kuota: tiap kelompok yang lewat kuota mengurangi 10.
  const kuota = 20 - (needOver > 0 ? 10 : 0) - (wantOver > 0 ? 10 : 0);
  // Tagihan: proporsi lunas; tanpa tagihan dianggap aman.
  const tagihan = billsTotal > 0 ? (billsPaid / billsTotal) * 10 : 10;
  const parts = [
    { key: 'arus', label: 'Arus kas', score: Math.round(arus), max: 40 },
    { key: 'tabungan', label: 'Tabungan', score: Math.round(tabungan), max: 30 },
    { key: 'kuota', label: 'Kuota 50/30/20', score: kuota, max: 20 },
    { key: 'tagihan', label: 'Tagihan lunas', score: Math.round(tagihan), max: 10 },
  ];
  const total = clamp(parts.reduce((a, p) => a + p.score, 0), 0, 100);
  const label = total >= 80 ? 'Sangat sehat' : total >= 60 ? 'Sehat' : total >= 40 ? 'Perlu perhatian' : 'Perlu dibenahi';
  return { total, label, parts };
}

/** Kalimat wawasan polos dari data bulan ini. rpFn memformat rupiah. */
export function insights({ income = 0, expense = 0, saved = 0, saveTarget = 0, topCategory = null, wantOver = 0, needOver = 0, billsDue = 0 } = {}, rpFn) {
  const out = [];
  if (income > 0 && expense < income) {
    out.push({ icon: 'piggy', title: `Kamu bisa menyisihkan ${rpFn(income - expense)} bulan ini`, body: 'Pemasukanmu lebih besar dari pengeluaran. Pindahkan ke tujuan tabungan agar tidak ikut terpakai.' });
  }
  if (expense > income && income > 0) {
    out.push({ icon: 'warn', title: `Pengeluaran lebih besar ${rpFn(expense - income)} dari pemasukan`, body: 'Cek kategori terbesar di bawah, lalu kurangi yang paling mudah dulu.' });
  }
  if (saveTarget > 0 && saved < saveTarget) {
    out.push({ icon: 'target', title: `Tabungan kurang ${rpFn(saveTarget - saved)} dari target`, body: 'Setor sedikit demi sedikit di Rencana, ayam celenganmu menunggu.' });
  }
  if (topCategory && topCategory.amount > 0) {
    out.push({ icon: 'chart', title: `Pengeluaran terbesar: ${topCategory.name} ${rpFn(topCategory.amount)}`, body: 'Kalau ini bisa dikurangi sedikit saja, tabunganmu bertambah.' });
  }
  if (wantOver > 0) out.push({ icon: 'percent', title: `Keinginan lewat kuota ${rpFn(wantOver)}`, body: 'Tahan dulu belanja keinginan sampai bulan depan.' });
  if (needOver > 0) out.push({ icon: 'percent', title: `Kebutuhan lewat kuota ${rpFn(needOver)}`, body: 'Periksa tagihan dan belanja pokok bulan ini.' });
  if (billsDue > 0) out.push({ icon: 'bell', title: `Ada ${billsDue} tagihan belum lunas bulan ini`, body: 'Tandai lunas di Rencana setelah dibayar agar tidak terlupa.' });
  if (!out.length) out.push({ icon: 'ok', title: 'Keuanganmu terlihat rapi', body: 'Terus catat pemasukan dan pengeluaran agar wawasan ini makin tepat.' });
  return out;
}
