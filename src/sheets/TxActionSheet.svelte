<script>
  import Sheet from '../components/Sheet.svelte';
  import Icon from '../components/Icon.svelte';
  import Tag from '../components/Tag.svelte';
  import { api, friendly } from '../lib/api.js';
  import { bump, refreshAccounts } from '../lib/state.svelte.js';
  import { closeSheet, openSheet, toast } from '../lib/ui.svelte.js';
  import { sourceLabel } from '../lib/meta.js';
  import { signed, dateShort, timeLabel, todayISO } from '../lib/format.js';

  let { tx } = $props();
  let error = $state(''), photo = $state(null), photoGone = $state(false);

  $effect(() => {
    if (!tx.has_photo) return;
    let live = true;
    api.getTxPhoto(tx.id).then((r) => { if (live) photo = r.photo; }).catch(() => {});
    return () => { live = false; };
  });
  const base = (occurred_on) => ({ account_id: tx.account_id, kind: tx.kind, name: tx.name, amount: tx.amount, source: tx.source, bucket: tx.bucket, occurred_on, category_id: tx.category_id ?? null });

  async function remove() {
    // Ambil foto dulu (bila belum termuat) agar Urungkan bisa mengembalikannya juga.
    let savedPhoto = photo;
    if (tx.has_photo && !savedPhoto) { try { savedPhoto = (await api.getTxPhoto(tx.id)).photo; } catch { /* foto tidak ikut kembali */ } }
    try {
      await api.deleteTransaction(tx.id); await refreshAccounts(); bump(); closeSheet();
      toast('Transaksi dihapus.', { label: 'Urungkan', fn: () => undo(savedPhoto) });
    } catch (e) { error = friendly(e); }
  }
  async function duplicate() {
    let savedPhoto = photoGone ? null : photo;
    if (tx.has_photo && !photoGone && !savedPhoto) { try { savedPhoto = (await api.getTxPhoto(tx.id)).photo; } catch { /* duplikat tanpa foto */ } }
    try {
      await api.addTransaction({ ...base(todayISO()), photo: savedPhoto, clear_photo: false });
      await refreshAccounts(); bump(); closeSheet(); toast('Transaksi diduplikat untuk hari ini.');
    } catch (e) { error = friendly(e); }
  }
  async function undo(savedPhoto) {
    try {
      await api.addTransaction({ ...base(tx.occurred_on), photo: savedPhoto ?? null, clear_photo: false });
      await refreshAccounts(); bump(); toast('Transaksi dikembalikan.');
    } catch (e) { toast(friendly(e)); }
  }
  async function removePhoto() {
    try {
      await api.updateTransaction(tx.id, { ...base(tx.occurred_on), photo: null, clear_photo: true });
      photo = null; photoGone = true; bump(); toast('Bukti/foto lampiran dihapus. Transaksinya tetap ada.');
    } catch (e) { error = friendly(e); }
  }
</script>

<Sheet title={tx.name}>
  <div class="list">
    <div class="setting row--static"><span class="setting__text"><span class="setting__desc">Jumlah</span><span class="setting__title {tx.kind === 'income' ? 'money--income' : 'money--expense'}">{signed(tx.kind, tx.amount)}</span></span></div>
    <div class="setting row--static"><span class="setting__text"><span class="setting__desc">Jenis</span><span class="setting__title">{#if tx.kind === 'income'}<Tag kind="pos" label={'Pemasukan · ' + sourceLabel(tx.source)} icon="income" />{:else}<Tag kind={tx.bucket} />{/if}</span></span></div>
    <div class="setting row--static"><span class="setting__text"><span class="setting__desc">Tanggal dan akun</span><span class="setting__title">{dateShort(tx.occurred_on)} · {timeLabel(tx.created_at)} · {tx.account_name}</span></span></div>
    {#if tx.category_name}<div class="setting row--static"><span class="setting__text"><span class="setting__desc">Kategori</span><span class="setting__title">{tx.category_name}</span></span></div>{/if}
  </div>
  {#if tx.has_photo && !photoGone}
    <section class="stack-8" aria-label="Bukti struk atau foto lampiran">
      <div class="section__title">Bukti struk / foto lampiran</div>
      {#if photo}<img class="tx-photo-big" src={photo} alt="Bukti struk / foto lampiran transaksi {tx.name}" />{:else}<p class="hint">Memuat foto…</p>{/if}
      <button type="button" class="btn btn--secondary btn--block" onclick={removePhoto}><Icon name="trash" size="icon--sm" />Hapus bukti / foto lampiran</button>
      <p class="hint">Menghapus foto tidak menghapus transaksinya.</p>
    </section>
  {/if}
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  <div class="two-col">
    <button type="button" class="btn btn--secondary btn--lg" onclick={() => openSheet('catat', { tx })}><Icon name="edit" size="icon--sm" />Ubah</button>
    <button type="button" class="btn btn--secondary btn--lg" onclick={duplicate}><Icon name="copy" size="icon--sm" />Duplikat hari ini</button>
    <button type="button" class="btn btn--danger btn--lg" onclick={remove}><Icon name="trash" size="icon--sm" />Hapus</button>
  </div>
</Sheet>

<style>
  .tx-photo-big { max-width: 100%; max-height: 420px; border-radius: var(--radius-md); object-fit: contain; justify-self: start; }
</style>
