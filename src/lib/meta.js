// Istilah & konsep bersama: satu sumber kebenaran untuk onboarding, Beranda, Rencana, Bantuan.
// Bahasa: "kamu", "dompet" (bukan akun), "cadangan" (bukan backup), "kelompok" (bukan bucket).
export const BUCKETS = {
  need: {
    label: 'Kebutuhan', icon: 'basket',
    desc: 'Pengeluaran wajib agar hidup berjalan.',
    examples: 'Makan pokok, sewa/kos, listrik & air, transport kerja, pulsa, obat, cicilan wajib.',
  },
  want: {
    label: 'Keinginan', icon: 'sparkles',
    desc: 'Pengeluaran yang menyenangkan, tapi bisa ditunda.',
    examples: 'Makan di luar, kopi kekinian, nonton, belanja hobi, langganan hiburan, liburan.',
  },
  save: {
    label: 'Tabungan', icon: 'piggy',
    desc: 'Uang yang disisihkan untuk tujuan, bukan dibelanjakan.',
    examples: 'Dana darurat, liburan, laptop, pendidikan — dicatat sebagai setoran tujuan di Rencana.',
  },
};
export const SOURCES = [
  { value: 'gaji', label: 'Gaji' }, { value: 'bonus', label: 'Bonus' }, { value: 'freelance', label: 'Freelance' },
  { value: 'investasi', label: 'Investasi' }, { value: 'hadiah', label: 'Hadiah' }, { value: 'lainnya', label: 'Lainnya' },
];
export const sourceLabel = (v) => SOURCES.find((s) => s.value === v)?.label ?? v;
export const ACCOUNT_KINDS = [
  { value: 'cash', label: 'Tunai', icon: 'cash' }, { value: 'bank', label: 'Bank', icon: 'bank' }, { value: 'ewallet', label: 'E-Wallet', icon: 'phone' },
];
export const accountIcon = (k) => ACCOUNT_KINDS.find((a) => a.value === k)?.icon ?? 'wallet';

/** Penjelasan konsep untuk halaman Bantuan (dan dirujuk onboarding). */
export const HELP_TOPICS = [
  {
    id: 'kuota', icon: 'percent', title: 'Kuota 50/30/20 itu apa?',
    body: [
      'Setiap pemasukan bulan ini dibagi jadi tiga kelompok: Kebutuhan, Keinginan, dan Tabungan. Rasio awalnya 50% / 30% / 20%, bisa kamu ubah di Pengaturan (total harus 100%).',
      'Contoh: pemasukan Rp5.000.000 sebulan berarti kuota Kebutuhan Rp2.500.000, Keinginan Rp1.500.000, dan target Tabungan Rp1.000.000.',
      'Kuota Kebutuhan dan Keinginan berkurang saat kamu mencatat pengeluaran. Kuota Tabungan berbeda: ia terisi saat kamu menyetor ke tujuan (lihat topik Tabungan & tujuan).',
      'Kuota hanya panduan, bukan larangan. Melebihi kuota tidak dilarang aplikasi — kamu hanya diberi tahu.',
    ],
  },
  {
    id: 'kebutuhan-keinginan', icon: 'basket', title: 'Kebutuhan vs Keinginan',
    body: [
      `Kebutuhan: ${BUCKETS.need.desc} Contohnya ${BUCKETS.need.examples.toLowerCase()}`,
      `Keinginan: ${BUCKETS.want.desc} Contohnya ${BUCKETS.want.examples.toLowerCase()}`,
      'Ragu? Tanya: "Kalau ini tidak dibeli bulan ini, apakah hidupku terganggu?" Kalau ya, Kebutuhan. Kalau hanya kurang seru, Keinginan. Makan pokok itu Kebutuhan; makan di restoran favorit itu Keinginan.',
    ],
  },
  {
    id: 'tabungan-tujuan', icon: 'piggy', title: 'Tabungan & tujuan',
    body: [
      'Kuota Tabungan di Beranda terisi dari setoran tujuan di tab Rencana. Belum ada tujuan, kuota Tabungan belum terisi.',
      'Saat menyetor, kamu memilih dompet sumber. Saldo dompet itu berkurang sebesar setoran — uangnya berpindah ke tujuan, bukan hilang dan bukan pengeluaran. Karena itu setoran tidak mengurangi kuota Kebutuhan/Keinginan dan tidak dihitung sebagai pengeluaran di Laporan.',
      'Menghapus setoran mengembalikan uangnya ke dompet sumber. Setoran lama dari versi aplikasi sebelumnya tidak punya dompet sumber, jadi saldomu tidak berubah karenanya; setoran seperti itu ditandai "setoran lama".',
      'Kalender di Rencana menandai tanggal setoran dan tenggat tujuan. Ketuk tanggal untuk melihat setoran hari itu atau menambah setoran pada tanggal tersebut.',
    ],
  },
  {
    id: 'tagihan-lunas', icon: 'bell', title: 'Tagihan & tandai lunas',
    body: [
      'Tagihan adalah pengingat pembayaran berulang (listrik, sewa, internet). Saat menandai lunas, kamu bisa sekaligus mencatatnya sebagai pengeluaran Kebutuhan: pilih dompet pembayar, tanggal, dan nominalnya (boleh beda dari nominal tagihan).',
      'Pengeluaran itu mengurangi saldo dompet dan kuota Kebutuhan, sama seperti mencatat manual. Tagihan yang sudah lunas bulan ini tidak bisa dicatat dua kali.',
      'Salah tandai? Batalkan lunas: tanda dan pengeluaran terkaitnya dihapus, saldo kembali seperti semula.',
    ],
  },
  {
    id: 'dompet-saldo', icon: 'wallet', title: 'Dompet & saldo',
    body: [
      'Dompet adalah tempat uangmu: tunai, bank, atau e-wallet. Saldo dompet = saldo awal + pemasukan − pengeluaran − setoran tujuan dari dompet itu.',
      'Saldo awal adalah uang yang sudah ada saat kamu mulai memakai aplikasi; ia bukan pemasukan, jadi tidak masuk kuota. Mengubah saldo awal langsung mengubah saldo dompet.',
      'Pengeluaran boleh melebihi saldo, tapi aplikasi memperingatkan karena saldo dompet akan negatif — biasanya artinya ada pemasukan atau saldo awal yang belum dicatat.',
      'Dompet yang disembunyikan bisa ditampilkan lagi di menu Dompet; riwayatnya tidak pernah dihapus.',
    ],
  },
  {
    id: 'cadangan-pin', icon: 'lock', title: 'Cadangan & PIN',
    body: [
      'Semua data hanya ada di HP ini, tanpa internet dan tanpa akun. Cadangan adalah berkas .json milikmu sendiri; simpan di tempat aman karena berkasnya tidak terenkripsi.',
      'PIN hanya menahan orang lain membuka aplikasi; data di HP tidak dienkripsi. Kalau PIN lupa dan kamu tidak punya cadangan, data tidak bisa dibuka lagi — karena itu aplikasi meminta cadangan atau konfirmasi risiko sebelum PIN pertama aktif.',
      'Aplikasi terkunci ulang bila ditinggal di latar belakang lebih dari 30 detik. Formulir yang belum disimpan akan hilang saat terkunci, jadi simpan dulu sebelum berpindah aplikasi.',
      'Setelah memulihkan cadangan, data sebelum pemulihan disimpan sebagai "cadangan darurat" di HP ini dan bisa dipulihkan lagi dari menu Cadangkan dan pulihkan.',
    ],
  },
  {
    id: 'notifikasi', icon: 'bell', title: 'Pengingat & notifikasi',
    body: [
      'Pengingat tagihan jatuh tempo, kuota hampir habis, dan cadangan berkala selalu tampil di Beranda. Notifikasi sistem bersifat opt-in: mati secara bawaan dan hanya diminta izinnya saat kamu menyalakannya di Pengaturan.',
      'Ambang kuota (80/90/100%) dan jangka pengingat cadangan (7/14/30 hari) bisa diatur. Setiap kejadian hanya diingatkan sekali agar tidak mengganggu.',
      'Semua pengingat dihitung di HP ini; tidak ada data yang dikirim ke mana pun.',
    ],
  },
  {
    id: 'scan-struk', icon: 'camera', title: 'Scan struk',
    body: [
      'Bila tombol scan struk tersedia di formulir Catat, struk dibaca di HP ini (tanpa internet) dan hasilnya mengisi formulir untuk kamu periksa dan koreksi sebelum disimpan. Hasil bacaan tidak pernah disimpan otomatis.',
      'Periksa selalu nominal, tanggal, dan kelompoknya (Kebutuhan/Keinginan) — struk buram bisa terbaca keliru. Tanpa scan pun, mencatat manual lewat tombol Catat selalu bisa.',
    ],
  },
];
