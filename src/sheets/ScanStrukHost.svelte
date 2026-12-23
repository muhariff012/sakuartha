<script>
  // Pembungkus integrasi ScanStrukSheet: menyediakan daftar dompet dan menyimpan
  // hasil yang SUDAH diperiksa/diedit pengguna sebagai transaksi pengeluaran.
  // Fungsi onSave dibuat di sini (bukan lewat props SheetHost yang dibekukan).
  import ScanStrukSheet from './ScanStrukSheet.svelte';
  import { api } from '../lib/api.js';
  import { app, bump, refreshAccounts } from '../lib/state.svelte.js';
  import { toast } from '../lib/ui.svelte.js';
  import { BUCKETS } from '../lib/meta.js';
  import { rp } from '../lib/format.js';

  const accounts = app.accounts.map((a) => ({ id: a.id, name: a.name, balance: a.balance }));
  const defaultAccountId = app.accounts.some((a) => a.id === app.settings.last_account_id)
    ? app.settings.last_account_id : (app.accounts[0]?.id ?? null);

  async function onSave(tx) {
    const r = await api.addTransaction({
      account_id: tx.account_id, kind: 'expense', name: tx.name || null,
      amount: tx.amount, source: app.settings.last_source ?? 'gaji',
      bucket: tx.bucket, occurred_on: tx.occurred_on,
      photo: tx.photo ?? null, clear_photo: false,
    });
    await refreshAccounts(); bump();
    const q = r.quota;
    if (q && q.state !== 'ok') toast(`Struk dicatat ${rp(tx.amount)}. Kuota ${BUCKETS[q.bucket].label} ${q.state === 'over' ? 'terlampaui' : 'hampir habis'} (${q.pct}%).`);
    else toast(`Struk dicatat: ${tx.name || 'pengeluaran'} ${rp(tx.amount)}${tx.photo ? ' Bukti struk tersimpan.' : ''}`);
  }
</script>

<ScanStrukSheet {accounts} {defaultAccountId} {onSave} />
