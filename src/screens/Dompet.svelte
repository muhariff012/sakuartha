<script>
  import AppBar from '../components/AppBar.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, data, refreshAccounts, bump } from '../lib/state.svelte.js';
  import { openSheet, toast } from '../lib/ui.svelte.js';
  import { accountIcon, ACCOUNT_KINDS } from '../lib/meta.js';
  import { rp, dateShort } from '../lib/format.js';

  let transfers = $state([]);
  $effect(() => {
    data.version; refreshAccounts().catch(() => {});
    let live = true;
    api.listTransfers().then((t) => { if (live) transfers = t; }).catch(() => {});
    return () => { live = false; };
  });
  const total = $derived(app.accounts.reduce((s, a) => s + a.balance, 0));
  const kindLabel = (k) => ACCOUNT_KINDS.find((x) => x.value === k)?.label ?? k;

  async function showAgain(a) {
    try {
      app.accounts = await api.restoreAccount(a.id);
      await refreshAccounts(); bump();
      toast(`Dompet "${a.name}" ditampilkan lagi.`, {
        label: 'Urungkan',
        fn: async () => {
          try { app.accounts = await api.archiveAccount(a.id); await refreshAccounts(); bump(); toast('Dompet disembunyikan lagi.'); }
          catch (e) { toast(friendly(e)); }
        },
      });
    } catch (e) { toast(friendly(e)); }
  }

  async function removeTransfer(t) {
    // Untuk Urungkan: pakai id dompet dari data; bila tidak ada, cocokkan dari nama.
    const byName = (name) => [...app.accounts, ...app.archivedAccounts].find((a) => a.name === name)?.id;
    const body = {
      from_account_id: t.from_account_id ?? byName(t.from_name),
      to_account_id: t.to_account_id ?? byName(t.to_name),
      amount: t.amount, occurred_on: t.occurred_on, note: t.note ?? null,
    };
    try {
      await api.deleteTransfer(t.id); await refreshAccounts(); bump();
      toast('Transfer dihapus, saldo kedua dompet kembali seperti semula.', {
        label: 'Urungkan',
        fn: async () => {
          try { await api.addTransfer(body); await refreshAccounts(); bump(); toast('Transfer dikembalikan.'); }
          catch (e) { toast(friendly(e)); }
        },
      });
    } catch (e) { toast(friendly(e)); }
  }
</script>

<AppBar title="Dompet" back="/lainnya" />
<main class="screen stack">
  <section class="card hero" aria-label="Total saldo semua dompet aktif"><div class="hero__label"><span>Total saldo dompet aktif</span></div><div class="hero__amount" data-testid="wallet-total">{rp(total)}</div><span class="hint">{app.accounts.length} dompet aktif · saldo = saldo awal + pemasukan − pengeluaran − setoran tujuan + transfer masuk − transfer keluar</span></section>
  <div class="list" data-testid="accounts">
    {#each app.accounts as a (a.id)}
      <button type="button" class="setting" onclick={() => openSheet('akun', { account: a })}>
        <span class="setting__icon"><Icon name={accountIcon(a.kind)} /></span>
        <span class="setting__text"><span class="setting__title">{a.name}</span><span class="setting__desc">{kindLabel(a.kind)}{a.balance < 0 ? ' · saldo negatif, periksa saldo awal/pemasukan' : ''}</span></span>
        <span class="setting__trail money">{rp(a.balance)}</span>
      </button>
    {/each}
  </div>
  <button type="button" class="btn btn--secondary btn--block" onclick={() => openSheet('akun')}><Icon name="plus" size="icon--sm" />Tambah dompet</button>

  <section class="stack-8" aria-label="Transfer antar dompet">
    <div class="section"><h2 class="section__title">Transfer antar dompet</h2></div>
    <p class="hint">Memindahkan uang dari satu dompet ke dompet lain, misalnya tarik tunai dari bank. Transfer <strong>bukan pemasukan dan bukan pengeluaran</strong>, jadi kuota tidak berubah — total uangmu tetap sama, hanya tempatnya berpindah.</p>
    <button type="button" class="btn btn--block" onclick={() => openSheet('transfer')} data-testid="open-transfer"><Icon name="repeat" size="icon--sm" />Transfer antar dompet</button>
    {#if transfers.length}
      <div class="list" data-testid="transfers">
        {#each transfers.slice(0, 10) as t (t.id)}
          <div class="setting row--static">
            <span class="setting__icon"><Icon name="repeat" /></span>
            <span class="setting__text">
              <span class="setting__title">{t.from_name} → {t.to_name}</span>
              <span class="setting__desc">{dateShort(t.occurred_on)}{t.note ? ` · ${t.note}` : ''}</span>
            </span>
            <span class="setting__trail money">{rp(t.amount)}</span>
            <button type="button" class="btn btn--icon" aria-label="Hapus transfer {rp(t.amount)} dari {t.from_name} ke {t.to_name}" onclick={() => removeTransfer(t)}><Icon name="trash" size="icon--sm" /></button>
          </div>
        {/each}
      </div>
      {#if transfers.length > 10}<p class="hint">Menampilkan 10 transfer terakhir dari {transfers.length} transfer.</p>{/if}
    {:else}
      <p class="hint">Belum ada transfer. Riwayat transfer terakhirmu akan muncul di sini.</p>
    {/if}
  </section>

  {#if app.archivedAccounts.length}
    <section class="stack-8" aria-label="Dompet tersembunyi">
      <div class="section"><h2 class="section__title">Dompet tersembunyi</h2></div>
      <p class="hint">Dompet ini tidak muncul di pilihan pembayaran, tapi riwayatnya tetap utuh. Tampilkan lagi kapan pun.</p>
      <div class="list" data-testid="archived-accounts">
        {#each app.archivedAccounts as a (a.id)}
          <div class="setting row--static">
            <span class="setting__icon"><Icon name="eye-off" /></span>
            <span class="setting__text"><span class="setting__title">{a.name}</span><span class="setting__desc">{kindLabel(a.kind)} · saldo {rp(a.balance)}</span></span>
            <button type="button" class="btn btn--secondary" onclick={() => showAgain(a)}><Icon name="eye" size="icon--sm" />Tampilkan lagi</button>
          </div>
        {/each}
      </div>
    </section>
  {/if}
</main>
