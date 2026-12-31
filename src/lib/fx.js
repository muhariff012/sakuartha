// Kurs USD/IDR untuk tampilan Dollar AS. Hanya diambil online atas permintaan
// pengguna (memilih USD / tombol segarkan) — tidak pernah otomatis, dan tidak
// ada data keuangan yang dikirim, hanya permintaan kurs publik tanpa kunci API.
// Dua sumber bebas saling menjadi cadangan; hasil di luar rentang wajar ditolak.
const SOURCES = [
  {
    name: 'Frankfurter (ECB)',
    url: 'https://api.frankfurter.dev/v1/latest?base=USD&symbols=IDR',
    parse: (j) => ({ rate: Number(j?.rates?.IDR), date: String(j?.date ?? '') }),
  },
  {
    name: 'ExchangeRate-API',
    url: 'https://open.er-api.com/v6/latest/USD',
    parse: (j) => ({ rate: Number(j?.rates?.IDR), date: String(j?.time_last_update_utc ?? '').slice(0, 25) }),
  },
];

/** Mengambil kurs terbaru; melempar Error bila offline/semua sumber gagal. */
export async function fetchUsdIdrRate() {
  if (typeof navigator !== 'undefined' && navigator.onLine === false) throw new Error('offline');
  let lastError;
  for (const s of SOURCES) {
    try {
      const ctrl = new AbortController();
      const timer = setTimeout(() => ctrl.abort(), 12000);
      const res = await fetch(s.url, { signal: ctrl.signal, cache: 'no-store' });
      clearTimeout(timer);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      const { rate, date } = s.parse(await res.json());
      if (!(rate >= 1000 && rate <= 100000)) throw new Error('kurs di luar rentang wajar');
      return { rate, date: date || new Date().toISOString().slice(0, 10), source: s.name };
    } catch (e) { lastError = e; }
  }
  throw lastError ?? new Error('kurs tidak tersedia');
}
