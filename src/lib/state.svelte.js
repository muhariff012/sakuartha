import { api } from './api.js';
import { rp, todayISO, setLocale, setCurrency } from './format.js';
import { sendSystemNotification } from './notify.js';

/** Status global kecil: pengaturan, dompet (aktif + tersembunyi), snapshot darurat, kunci. */
export const app = $state({
  ready: false, settings: null, accounts: [], archivedAccounts: [], snapshots: [],
  lock: { enabled: false, retry_after_ms: 0 }, locked: false,
});
/** Naik setiap ada perubahan data; layar memuat ulang dirinya dengan membaca nilai ini di $effect. */
export const data = $state({ version: 0 });
export const bump = () => { data.version += 1; };
/** Bantuan konsep dibuka dari mana pun (Beranda/Rencana) lewat menu Lainnya. */
export const help = $state({ open: false, topic: '' });
/** Tab Rencana terakhir dibuka; banner Beranda mengarahkannya ke 'berulang'. */
export const rencanaTab = $state({ value: 'tujuan' });
export function openHelp(topic = '') { help.topic = topic; help.open = true; }

export function applyLocale() {
  const l = app.settings?.locale === 'en-US' ? 'en-US' : 'id-ID';
  document.documentElement.lang = l;
  setLocale(l);
}
export function applyCurrency() { setCurrency(app.settings?.currency, app.settings?.fx_rate); }
export function applyTheme() {
  const t = app.settings?.theme ?? 'system';
  if (t === 'system') delete document.documentElement.dataset.theme; else document.documentElement.dataset.theme = t;
}
function applyBootstrap(b) {
  app.settings = b.settings; app.accounts = b.accounts;
  app.archivedAccounts = b.archived_accounts ?? []; app.snapshots = b.snapshots ?? [];
  app.lock = b.lock;
}
export async function load() {
  const b = await api.bootstrap();
  applyBootstrap(b); app.locked = b.lock.enabled; app.ready = true;
  applyTheme(); applyLocale(); applyCurrency();
}
export async function refreshAccounts() {
  const b = await api.bootstrap();
  app.accounts = b.accounts; app.archivedAccounts = b.archived_accounts ?? []; app.snapshots = b.snapshots ?? [];
}
export async function setSetting(key, value) { app.settings = await api.setSetting(key, value); if (key === 'theme') applyTheme(); if (key === 'locale') applyLocale(); if (['currency','fx_rate'].includes(key)) applyCurrency(); }
export async function refreshLock() { const b = await api.bootstrap(); applyBootstrap(b); }

/**
 * Peringatan saldo negatif untuk formulir pengeluaran/setoran/tagihan.
 * `alreadyCounted` = nominal lama transaksi yang sedang diubah (sudah mengurangi saldo).
 * Mengembalikan teks peringatan atau null. Dipakai GoalSheet/BillSheet; CatatSheet
 * (jalur integrasi) tinggal memanggil helper yang sama sebelum Simpan.
 */
export function balanceWarning(account, amount, alreadyCounted = 0) {
  if (!account || !(amount > 0)) return null;
  const after = account.balance + alreadyCounted - amount;
  if (after >= 0) return null;
  return `Saldo ${account.name} akan negatif (${rp(after)}). Mungkin ada pemasukan atau saldo awal yang belum dicatat. Kamu tetap bisa menyimpan.`;
}
export const accountById = (id) => app.accounts.find((a) => a.id === id) ?? null;

/**
 * Notifikasi sistem lokal (opt-in, default mati). Kandidat pengingat dihitung core
 * (home.notices); di sini hanya dikirim sekali per kejadian (deduplikasi per key,
 * disimpan di pengaturan notify_state) dan hanya bila izin sudah diberikan.
 * Izin TIDAK pernah diminta di sini — hanya saat pengguna menyalakan di Pengaturan.
 * Pengiriman lewat plugin Tauri notification (Android/desktop/Linux) atau Web Notification;
 * banner Beranda tetap menampilkan pengingat yang sama.
 */
let firing = false;
export async function fireSystemNotices(notices) {
  if (firing || !app.settings?.notify_enabled || !notices?.length) return;
  firing = true;
  try {
    let seen = {};
    try { seen = JSON.parse(app.settings.notify_state || '{}'); } catch { seen = {}; }
    const today = todayISO();
    const fresh = notices.filter((n) => !seen[n.key]);
    if (!fresh.length) return;
    for (const n of fresh) {
      await sendSystemNotification(n.title, n.body); // gagal = banner Beranda tetap tampil
      seen[n.key] = today;
    }
    // Buang catatan lama (>60 hari) agar state tidak membengkak.
    for (const k of Object.keys(seen)) {
      if ((Date.parse(today) - Date.parse(seen[k])) / 86_400_000 > 60) delete seen[k];
    }
    app.settings = await api.setSetting('notify_state', JSON.stringify(seen));
  } catch { /* notifikasi gagal tidak boleh mengganggu pencatatan */ } finally { firing = false; }
}
