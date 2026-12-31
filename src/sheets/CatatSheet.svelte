<script>
  import Sheet from '../components/Sheet.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import Banner from '../components/Banner.svelte';
  import { app, bump, refreshAccounts, balanceWarning, accountById } from '../lib/state.svelte.js';
  import { closeSheet, openSheet, toast } from '../lib/ui.svelte.js';
  import { SOURCES, BUCKETS } from '../lib/meta.js';
  import { todayISO, addDays, monthOf, rp } from '../lib/format.js';
  import { compressPhoto } from '../lib/photo.js';

  let { tx = null, initialKind = 'expense' } = $props();
  const today = todayISO(), yesterday = addDays(today, -1);
  const lastOk = app.accounts.some((a) => a.id === app.settings.last_account_id);

  let kind = $state(tx?.kind ?? initialKind);
  let amount = $state(tx?.amount ?? 0);
  let bucket = $state(tx?.bucket ?? null);
  let name = $state(tx?.name ?? '');
  let date = $state(tx?.occurred_on ?? today);
  let accountId = $state(tx?.account_id ?? (lastOk ? app.settings.last_account_id : app.accounts[0]?.id));
  let source = $state(tx?.source ?? app.settings.last_source ?? 'gaji');
  let categoryId = $state(tx?.category_id ?? null), categories = $state([]);
  // Foto lampiran: photo = foto baru (data URL JPEG terkompres), existingPhoto = foto lama dari backend,
  // photoRemoved = pengguna menghapus foto lama. Tanpa ketiganya, foto lama tidak diubah backend.
  let photo = $state(null), existingPhoto = $state(null), photoRemoved = $state(false), photoError = $state('');
  let cameraInput, fileInput;
  const preview = $derived(photo ?? (photoRemoved ? null : existingPhoto));
  let errors = $state({}), formError = $state(''), saving = $state(false), quotas = $state(null), pickDate = $state(false);

  $effect(() => { let live = true; api.listCategories().then((c) => { if (live) categories = c; }).catch(() => {}); return () => { live = false; }; });
  $effect(() => {
    if (!tx?.has_photo) return;
    let live = true;
    api.getTxPhoto(tx.id).then((r) => { if (live) existingPhoto = r.photo; })
      .catch(() => { if (live) photoError = 'Foto lama tidak bisa dimuat, tapi tetap tersimpan bila tidak kamu ubah.'; });
    return () => { live = false; };
  });

  async function onPhoto(e) {
    const file = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (!file) return;
    photoError = '';
    try { photo = await compressPhoto(file); photoRemoved = false; }
    catch { photoError = 'Foto tidak bisa dibaca. Coba foto lain.'; }
  }
  function removePhoto() { photo = null; photoRemoved = true; photoError = ''; }

  // Sisa kuota per bucket pada bulan terpilih, supaya Kebutuhan dan Keinginan bisa dibandingkan.
  $effect(() => {
    const m = /^\d{4}-\d{2}-\d{2}$/.test(date) ? monthOf(date) : null;
    let live = true;
    if (m) api.getHome(m).then((h) => { if (live) quotas = h.quotas; }).catch(() => {});
    return () => { live = false; };
  });
  const sub = (b) => (!quotas ? 'Belum ada pemasukan bulan ini' : quotas[b].left >= 0 ? `Sisa ${rp(quotas[b].left)}` : `Lebih ${rp(-quotas[b].left)}`);

  function validate() {
    const e = {};
    if (!(amount > 0)) e.amount = 'Jumlah harus lebih dari 0.';
    if (kind === 'expense' && !bucket) e.bucket = 'Pilih Kebutuhan atau Keinginan.';
    if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) e.date = 'Tanggal tidak valid.';
    errors = e;
    return Object.keys(e).length === 0;
  }

  async function submit() {
    if (saving || !validate()) return;
    saving = true; formError = '';
    const payload = { account_id: accountId, kind, name: name.trim() || null, amount, source, bucket: kind === 'expense' ? bucket : null, occurred_on: date, category_id: categoryId, photo, clear_photo: photoRemoved && !photo };
    try {
      const r = tx ? await api.updateTransaction(tx.id, payload) : await api.addTransaction(payload);
      await refreshAccounts(); bump(); closeSheet();
      const q = r.quota;
      if (q && q.state !== 'ok') toast(`Kuota ${BUCKETS[q.bucket].label} ${q.state === 'over' ? 'terlampaui' : 'hampir habis'} (${q.pct}%).`);
      else toast(tx ? 'Perubahan disimpan.' : 'Transaksi dicatat.');
    } catch (e) { formError = friendly(e); } finally { saving = false; }
  }
</script>

<Sheet title={tx ? 'Ubah transaksi' : 'Catat transaksi'}>
  {#if !tx}<button type="button" class="btn btn--secondary btn--block" onclick={() => openSheet('scan')} data-testid="scan-struk-catat"><Icon name="camera" size="icon--sm" />Scan struk belanja</button><p class="hint">Foto struk dibaca di perangkat ini (offline), hasilnya bisa kamu periksa dan ubah dulu sebelum disimpan.</p>{/if}
  <div class="segmented" role="group" aria-label="Jenis transaksi">
    <button type="button" aria-pressed={kind === 'expense'} onclick={() => (kind = 'expense')}>Pengeluaran</button>
    <button type="button" aria-pressed={kind === 'income'} onclick={() => { kind = 'income'; errors.bucket = ''; }}>Pemasukan</button>
  </div>
  <AmountInput id="catat-amount" bind:value={amount} error={errors.amount} autofocus />

  {#if kind === 'expense'}
    <div class="field">
      <span class="field__label" id="catat-bucket">Termasuk</span>
      <div class="choice-grid" role="group" aria-labelledby="catat-bucket">
        {#each ['need', 'want'] as b (b)}
          <button type="button" class="choice choice--{b}" aria-pressed={bucket === b} onclick={() => { bucket = b; errors.bucket = ''; }}>
            <span class="choice__icon"><Icon name={BUCKETS[b].icon} /></span>
            <span class="choice__title">{BUCKETS[b].label}</span>
            <span class="choice__check"><Icon name="check" size="icon--sm" /></span>
            <span class="choice__sub">{sub(b)}</span>
          </button>
        {/each}
      </div>
      {#if errors.bucket}<span class="err"><Icon name="alert" size="icon--sm" />{errors.bucket}</span>{/if}
    </div>
  {/if}

  <div class="field">
    <label class="field__label" for="catat-name">Nama (opsional)</label>
    <input id="catat-name" class="input" bind:value={name} maxlength="80" autocomplete="off" placeholder={kind === 'expense' ? 'Misalnya: makan siang' : 'Misalnya: gaji bulanan'} />
  </div>

  <div class="field">
    <span class="field__label" id="catat-date">Tanggal</span>
    <div class="chips" role="group" aria-labelledby="catat-date">
      <button type="button" class="chip" aria-pressed={date === today && !pickDate} onclick={() => { date = today; pickDate = false; }}>{#if date === today && !pickDate}<Icon name="check" size="icon--sm" />{/if}Hari ini</button>
      <button type="button" class="chip" aria-pressed={date === yesterday && !pickDate} onclick={() => { date = yesterday; pickDate = false; }}>{#if date === yesterday && !pickDate}<Icon name="check" size="icon--sm" />{/if}Kemarin</button>
      <button type="button" class="chip" aria-pressed={pickDate || (date !== today && date !== yesterday)} aria-label="Pilih tanggal lain" onclick={() => (pickDate = true)}><Icon name="calendar" size="icon--sm" />Lain</button>
    </div>
    {#if pickDate || (date !== today && date !== yesterday)}<input class="input" type="date" bind:value={date} aria-label="Tanggal transaksi" aria-invalid={errors.date ? 'true' : undefined} />{/if}
    {#if errors.date}<span class="err"><Icon name="alert" size="icon--sm" />{errors.date}</span>{/if}
  </div>

  <div class="two-col">
    <div class="field">
      <label class="field__label" for="catat-acct">{kind === 'expense' ? 'Dibayar dari' : 'Masuk ke'}</label>
      <div class="select"><select id="catat-acct" class="input" bind:value={accountId}>{#each app.accounts as a (a.id)}<option value={a.id}>{a.name}</option>{/each}</select><Icon name="chevron-down" /></div>
    </div>
    {#if kind === 'income'}<div class="field">
      <label class="field__label" for="catat-src">Sumber pemasukan</label>
      <div class="select"><select id="catat-src" class="input" bind:value={source}>{#each SOURCES as s (s.value)}<option value={s.value}>{s.label}</option>{/each}</select><Icon name="chevron-down" /></div>
    </div>{/if}
  </div>
  <div class="field">
    <label class="field__label" for="catat-cat">Kategori (opsional)</label>
    <div class="select"><select id="catat-cat" class="input" bind:value={categoryId}>
      <option value={null}>Tanpa kategori</option>
      {#if tx?.category_id && !categories.some((c) => c.id === tx.category_id)}<option value={tx.category_id}>{tx.category_name ?? 'Kategori lama'}</option>{/if}
      {#each categories as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
    </select><Icon name="chevron-down" /></div>
    <span class="hint">{#if categories.length}Kategori mengelompokkan pengeluaran (misalnya Makan, Transport) dan bisa diberi batas bulanan di Rencana → Kategori. Boleh dikosongkan.{:else}Belum ada kategori. Buat dulu di Rencana → Kategori bila mau mengelompokkan pengeluaran dan memberi batas bulanan.{/if}</span>
  </div>

  <div class="field">
    <span class="field__label" id="catat-photo">Foto lampiran (opsional)</span>
    <span class="hint">Misalnya foto nota atau bukti bayar. Foto diperkecil otomatis dan hanya disimpan di perangkat ini, tidak dikirim ke mana pun.</span>
    {#if preview}<img class="tx-photo" src={preview} alt="Foto lampiran transaksi ini" />{/if}
    <div class="two-col" role="group" aria-labelledby="catat-photo">
      {#if preview}
        <button type="button" class="btn btn--secondary" onclick={() => fileInput.click()}><Icon name="image" size="icon--sm" />Ganti foto</button>
        <button type="button" class="btn btn--secondary" onclick={removePhoto}><Icon name="trash" size="icon--sm" />Hapus foto</button>
      {:else}
        <button type="button" class="btn btn--secondary" onclick={() => cameraInput.click()}><Icon name="camera" size="icon--sm" />Ambil foto</button>
        <button type="button" class="btn btn--secondary" onclick={() => fileInput.click()}><Icon name="image" size="icon--sm" />Pilih dari galeri</button>
      {/if}
    </div>
    <input bind:this={cameraInput} class="visually-hidden" type="file" accept="image/*" capture="environment" aria-label="Ambil foto lampiran dengan kamera" onchange={onPhoto} />
    <input bind:this={fileInput} class="visually-hidden" type="file" accept="image/*" aria-label="Pilih foto lampiran dari galeri" onchange={onPhoto} />
    {#if photoError}<span class="err" role="alert"><Icon name="alert" size="icon--sm" />{photoError}</span>{/if}
  </div>

  {#if kind === 'expense' && balanceWarning(accountById(accountId), amount, tx?.kind === 'expense' ? tx.amount : 0)}<Banner kind="warning" title="Saldo akan negatif">{balanceWarning(accountById(accountId), amount, tx?.kind === 'expense' ? tx.amount : 0)}</Banner>{/if}
  {#if formError}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{formError}</div>{/if}

  {#snippet footer()}<button type="button" class="btn btn--lg btn--block" aria-busy={saving} onclick={submit}>Simpan</button>{/snippet}
</Sheet>

<style>
  .tx-photo { max-width: 100%; max-height: 240px; border-radius: var(--radius-md); object-fit: contain; justify-self: start; }
  .visually-hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
</style>
