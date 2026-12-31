// SATU-SATUNYA tempat frontend memanggil Rust: satu fungsi per perintah #[tauri::command]. Tanpa jaringan.
import { invoke } from '@tauri-apps/api/core';
import { todayISO } from './format.js';

export class AppError extends Error {
  constructor(code, message) { super(message); this.code = code; }
}
function normalize(e) {
  if (e && typeof e === 'object' && typeof e.code === 'string') return new AppError(e.code, e.message ?? '');
  return new AppError('INTERNAL', typeof e === 'string' ? e : 'Terjadi kesalahan tak terduga.');
}
async function call(cmd, input) {
  try { return await (input === undefined ? invoke(cmd) : invoke(cmd, { input })); } catch (e) { throw normalize(e); }
}
/** Teks galat yang aman ditampilkan ke pengguna. */
export function friendly(e) {
  if (!(e instanceof AppError)) return 'Terjadi kesalahan tak terduga.';
  if (e.code === 'IO') return 'Tidak bisa mengakses penyimpanan HP. Coba lagi.';
  if (e.code === 'INTERNAL') return 'Terjadi kesalahan penyimpanan. Data kamu tidak diubah.';
  return e.message || 'Permintaan tidak bisa diproses.';
}

export const api = {
  bootstrap: () => call('bootstrap'),
  setSetting: (key, value) => call('set_setting', { key, value }),
  setRatio: (need, want, save) => call('set_ratio', { need, want, save }),
  addTransaction: (t) => call('add_transaction', t),
  updateTransaction: (id, t) => call('update_transaction', { id, ...t }),
  deleteTransaction: (id) => call('delete_transaction', { id }),
  listTransactions: (filter = {}) => call('list_transactions', filter),
  getHome: (month, today = todayISO()) => call('get_home', { month, today }),
  getReport: (period, reference) => call('get_report', { period, reference }),
  exportExcel: (range = {}) => call('export_excel', range),
  listAccounts: () => call('list_accounts'),
  addAccount: (a) => call('add_account', a),
  updateAccount: (id, a) => call('update_account', { id, ...a }),
  archiveAccount: (id) => call('archive_account', { id, restore: false }),
  restoreAccount: (id) => call('archive_account', { id, restore: true }),
  listGoals: () => call('list_goals'),
  addGoal: (g) => call('add_goal', g),
  updateGoal: (id, g) => call('update_goal', { id, ...g }),
  removeGoal: (id, mode) => call('remove_goal', { id, mode }),
  listContributions: (goal_id, month = null) => call('list_contributions', { goal_id, month }),
  /** Setoran semua tujuan dalam satu bulan (kalender tabungan). */
  listContributionsMonth: (month) => call('list_contributions', { goal_id: 0, month }),
  addContribution: (c) => call('add_contribution', c),
  deleteContribution: (id) => call('delete_contribution', { id }),
  listBills: () => call('list_bills'),
  addBill: (b) => call('add_bill', b),
  updateBill: (id, b) => call('update_bill', { id, ...b }),
  removeBill: (id) => call('remove_bill', { id }),
  /** opts: { record_expense, account_id, paid_on, amount, paid_tx_id } */
  setBillPaid: (id, month, opts = {}) => call('set_bill_paid', { id, month, ...opts }),
  setPin: (pin, old_pin, backup_ack = false) => call('set_pin', { pin, old_pin, backup_ack }),
  verifyPin: (pin) => call('verify_pin', { pin }),
  clearPin: (pin) => call('clear_pin', { pin }),
  /** Kategori pengeluaran + anggaran bulanan: [{ id, name, budget_monthly, spent_month, pct }] (budget 0 = tanpa batas). */
  listCategories: () => call('list_categories'),
  addCategory: (c) => call('add_category', c),
  removeCategory: (id) => call('remove_category', { id }),
  /** Transfer antar dompet: memindahkan saldo, bukan pemasukan/pengeluaran. */
  listTransfers: () => call('list_transfers'),
  addTransfer: (t) => call('add_transfer', t),
  deleteTransfer: (id) => call('delete_transfer', { id }),
  /** Transaksi berulang: tidak dicatat otomatis; run = catat sekarang, skip = lewati periode ini. */
  listRecurring: () => call('list_recurring'),
  addRecurring: (r) => call('add_recurring', r),
  removeRecurring: (id) => call('remove_recurring', { id }),
  runRecurring: (id) => call('run_recurring', { id }),
  skipRecurring: (id) => call('skip_recurring', { id }),
  /** Foto lampiran transaksi: { photo } data URL JPEG, atau photo null bila tidak ada. */
  getTxPhoto: (id) => call('get_tx_photo', { id }),
  /** password opsional: bila diisi, berkas cadangan terenkripsi kata sandi itu. */
  exportBackup: (password) => call('export_backup', { password: password ?? null }),
  markBackupDone: () => call('mark_backup_done'),
  validateBackup: (json, password) => call('validate_backup', { json, password: password ?? null }),
  importBackup: (json, password) => call('import_backup', { json, password: password ?? null }),
  /** Cadangan darurat di HP ini (snapshot sebelum pulihkan/migrasi). */
  validateSnapshot: (snapshot) => call('validate_backup', { json: '', snapshot, password: null }),
  importSnapshot: (snapshot) => call('import_backup', { json: '', snapshot, password: null }),
  /** Reset semua data (tema dipertahankan); backend menolak tanpa confirm "RESET". */
  resetData: () => call('reset_data', { confirm: 'RESET' }),
};
