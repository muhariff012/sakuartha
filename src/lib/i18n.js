// Bahasa antarmuka: Bahasa Indonesia (id-ID, bawaan) dan English (en-US).
// Pilihan disimpan di pengaturan `locale` (SQLite, ikut cadangan) dan
// diterapkan ke <html lang> serta format angka/tanggal di format.js.
export const LANGUAGES = [
  { value: 'id-ID', label: 'Bahasa Indonesia' },
  { value: 'en-US', label: 'English' },
];
export const isEnglish = (locale) => locale === 'en-US';

const ID = {
  settings: 'Pengaturan', appearance: 'Tampilan', theme: 'Tema', language: 'Bahasa',
  themeSystem: 'Ikuti sistem', themeLight: 'Putih', themeDark: 'Hitam',
  languageHint: 'Bahasa Pengaturan, menu utama, dan format tanggal/angka mengikuti pilihan ini. Mata uang tetap Rupiah (IDR).',
  ratio: 'Rasio anggaran', saveRatio: 'Simpan rasio', ratioSaved: 'Rasio disimpan.', learn: 'Pelajari konsepnya',
  ratioHint: 'Kuota tiap kelompok dihitung dari total pemasukan bulan itu. Totalnya harus 100%.',
  needs: 'Kebutuhan', wants: 'Keinginan', savingsNote: 'Tabungan terisi dari setoran tujuan.',
  reminders: 'Pengingat & notifikasi',
  remindersHint: 'Pengingat tagihan jatuh tempo, kuota hampir habis, dan cadangan berkala selalu tampil di Beranda. Notifikasi sistem bersifat opt-in (mati secara bawaan), dihitung di perangkat ini tanpa internet, dan tiap kejadian hanya diingatkan sekali.',
  notifyTitle: 'Notifikasi pengingat', on: 'Aktif', off: 'Mati',
  notifyDesc: 'izin hanya diminta saat kamu menyalakannya',
  quotaAt: 'Ingatkan kuota pada', backupAfter: 'Ingatkan cadangan setelah',
  used: 'terpakai', full: 'habis', days: 'hari',
  billsHint: 'Tagihan diingatkan 3 hari sebelum jatuh tempo, pada hari jatuh tempo, dan sekali sehari bila terlambat sampai ditandai lunas.',
  testNotify: 'Kirim notifikasi uji',
  general: 'Umum', currency: 'Mata uang', appLock: 'Kunci aplikasi',
  lockOn: 'Aktif: PIN diminta saat dibuka dan setelah 30 detik di latar belakang (formulir belum tersimpan akan hilang)',
  help: 'Bantuan & konsep', helpDesc: 'Kuota, tabungan, tagihan, cadangan & PIN',
  reset: 'Reset data', resetAll: 'Reset semua data…',
  resetHint: 'Menghapus semua transaksi, dompet, tujuan tabungan, tagihan, kategori, foto bukti struk, profil, dan PIN dari perangkat ini, lalu kembali ke layar awal. Tema dan bahasa dipertahankan.',
  navHome: 'Beranda', navInsights: 'Wawasan', navPlan: 'Rencana', navMore: 'Lainnya', navRecord: 'Catat',
  navRecordTx: 'Catat transaksi', navMain: 'Menu utama', navHint: 'Alt+1 sampai Alt+4 untuk pindah menu',
};
const EN = {
  settings: 'Settings', appearance: 'Appearance', theme: 'Theme', language: 'Language',
  themeSystem: 'Follow system', themeLight: 'Light', themeDark: 'Dark',
  languageHint: 'Settings, the main menu, and date/number formats follow this choice. Currency stays Rupiah (IDR).',
  ratio: 'Budget ratio', saveRatio: 'Save ratio', ratioSaved: 'Ratio saved.', learn: 'Learn the concept',
  ratioHint: 'Each group quota is calculated from that month\u2019s total income. The total must be 100%.',
  needs: 'Needs', wants: 'Wants', savingsNote: 'Savings fills up from goal deposits.',
  reminders: 'Reminders & notifications',
  remindersHint: 'Bill due dates, nearly-full quotas, and periodic backup reminders always show on Home. System notifications are opt-in (off by default), computed on this device without internet, and each event is reminded only once.',
  notifyTitle: 'Reminder notifications', on: 'On', off: 'Off',
  notifyDesc: 'permission is only requested when you turn this on',
  quotaAt: 'Remind about quota at', backupAfter: 'Remind about backup after',
  used: 'used', full: 'full', days: 'days',
  billsHint: 'Bills are reminded 3 days before the due date, on the due date, and once a day while overdue until marked paid.',
  testNotify: 'Send a test notification',
  general: 'General', currency: 'Currency', appLock: 'App lock',
  lockOn: 'On: PIN is requested when opening and after 30 seconds in the background (unsaved forms will be lost)',
  help: 'Help & concepts', helpDesc: 'Quotas, savings, bills, backup & PIN',
  reset: 'Reset data', resetAll: 'Reset all data…',
  resetHint: 'Deletes all transactions, wallets, savings goals, bills, categories, receipt photos, profile, and PIN from this device, then returns to the start screen. Theme and language are kept.',
  navHome: 'Home', navInsights: 'Insights', navPlan: 'Plan', navMore: 'More', navRecord: 'Record',
  navRecordTx: 'Record a transaction', navMain: 'Main menu', navHint: 'Alt+1 to Alt+4 to switch menus',
};
export const t = (locale) => (isEnglish(locale) ? EN : ID);
