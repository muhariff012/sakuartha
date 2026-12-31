// Uang = bilangan bulat rupiah; tanggal transaksi = tanggal kalender lokal 'YYYY-MM-DD'.
export const NB = '\u00a0';
export const MINUS = '\u2212';
let LOCALE = 'id-ID';
let nf = new Intl.NumberFormat(LOCALE);
let compactNf = new Intl.NumberFormat(LOCALE, { notation: 'compact', maximumFractionDigits: 1 });
/** Bahasa pilihan pengguna (Pengaturan > Bahasa): id-ID atau en-US. */
export function setLocale(locale) {
  LOCALE = locale === 'en-US' ? 'en-US' : 'id-ID';
  nf = new Intl.NumberFormat(LOCALE);
  compactNf = new Intl.NumberFormat(LOCALE, { notation: 'compact', maximumFractionDigits: 1 });
}

// Mata uang tampilan: data selalu tersimpan Rupiah (bilangan bulat). USD hanya
// konversi tampilan memakai kurs terakhir yang diambil online atas permintaan
// pengguna (Pengaturan > Mata uang); tanpa kurs valid tampilan tetap Rupiah.
let CURRENCY = 'IDR', FX_RATE = 0; // FX_RATE = Rupiah per 1 USD
export function setCurrency(currency, fxRate) {
  CURRENCY = currency === 'USD' && Number(fxRate) > 0 ? 'USD' : 'IDR';
  FX_RATE = Number(fxRate) || 0;
}
export const displayCurrency = () => CURRENCY;
const usdNf = () => new Intl.NumberFormat(LOCALE, { style: 'currency', currency: 'USD', minimumFractionDigits: 2, maximumFractionDigits: 2 });
function money(n) {
  return CURRENCY === 'USD' ? usdNf().format(Math.abs(n) / FX_RATE) : `Rp${NB}${nf.format(Math.abs(n))}`;
}
export function rp(n, { sign = false } = {}) {
  const s = money(n);
  if (n < 0) return MINUS + s;
  return sign && n > 0 ? '+' + s : s;
}
export const signed = (kind, amount) => (kind === 'income' ? '+' : MINUS) + money(amount);
export const compact = (n) => (CURRENCY === 'USD' ? '$' + compactNf.format(n / FX_RATE) : compactNf.format(n));

const pad = (n) => String(n).padStart(2, '0');
export const toISO = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
export const todayISO = () => toISO(new Date());
export const fromISO = (iso) => new Date(Number(iso.slice(0, 4)), Number(iso.slice(5, 7)) - 1, Number(iso.slice(8, 10)));
export const addDays = (iso, n) => { const d = fromISO(iso); d.setDate(d.getDate() + n); return toISO(d); };
export const monthOf = (iso) => iso.slice(0, 7);
export const thisMonth = () => monthOf(todayISO());
export function addMonths(ym, n) {
  const d = new Date(Number(ym.slice(0, 4)), Number(ym.slice(5, 7)) - 1 + n, 1);
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}`;
}
export const daysInMonth = (ym) => new Date(Number(ym.slice(0, 4)), Number(ym.slice(5, 7)), 0).getDate();
export const monthLabel = (ym) => new Intl.DateTimeFormat(LOCALE, { month: 'long', year: 'numeric' }).format(new Date(Number(ym.slice(0, 4)), Number(ym.slice(5, 7)) - 1, 1));
export const dateLabel = (iso) => new Intl.DateTimeFormat(LOCALE, { weekday: 'long', day: 'numeric', month: 'long' }).format(fromISO(iso));
export const dateShort = (iso) => new Intl.DateTimeFormat(LOCALE, { day: 'numeric', month: 'short', year: 'numeric' }).format(fromISO(iso));
export const timeLabel = (ms) => new Intl.DateTimeFormat(LOCALE, { hour: '2-digit', minute: '2-digit' }).format(new Date(ms));
export const digitsOf = (s) => String(s ?? '').replace(/\D/g, '');
export const groupDigits = (s) => (s ? nf.format(Number(s)) : '');
export const daysSince = (ms) => Math.floor((Date.now() - ms) / 86_400_000);
/** Senin pada minggu yang memuat tanggal ISO itu (minggu Senin–Minggu). */
export function startOfWeek(iso) {
  const d = fromISO(iso);
  const shift = (d.getDay() + 6) % 7; // Senin=0 .. Minggu=6
  d.setDate(d.getDate() - shift);
  return toISO(d);
}
export const thisWeek = () => startOfWeek(todayISO());
export const addWeeks = (weekStart, n) => addDays(weekStart, 7 * n);
/** Label minggu, misalnya "21–27 Des 2026" atau "28 Des 2026 – 3 Jan 2027". */
export function weekLabel(weekStart) {
  const end = addDays(weekStart, 6);
  const fmt = (iso, withYear) => new Intl.DateTimeFormat(LOCALE, { day: 'numeric', month: 'short', ...(withYear ? { year: 'numeric' } : {}) }).format(fromISO(iso));
  return weekStart.slice(0, 7) === end.slice(0, 7)
    ? `${Number(weekStart.slice(8))}–${fmt(end, true)}`
    : `${fmt(weekStart, weekStart.slice(0, 4) !== end.slice(0, 4))} – ${fmt(end, true)}`;
}
/** Rentang [dari, sampai) untuk laporan: minggu (Senin 'YYYY-MM-DD'), bulan ('YYYY-MM'), atau tahun ('YYYY'). */
export function rangeOf(period, ref) {
  if (period === 'mingguan') return { from: ref, to: addDays(ref, 7) };
  if (period === 'tahunan') return { from: `${ref}-01-01`, to: `${Number(ref) + 1}-01-01` };
  return { from: `${ref}-01`, to: `${addMonths(ref, 1)}-01` };
}
