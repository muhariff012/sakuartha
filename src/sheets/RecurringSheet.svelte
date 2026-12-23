<script>
  import Sheet from '../components/Sheet.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, bump } from '../lib/state.svelte.js';
  import { closeSheet, toast } from '../lib/ui.svelte.js';
  import { SOURCES, BUCKETS } from '../lib/meta.js';
  import { todayISO, rp } from '../lib/format.js';

  const FREQS = [
    { value: 'daily', label: 'Harian' },
    { value: 'weekly', label: 'Mingguan' },
    { value: 'monthly', label: 'Bulanan' },
  ];
  const lastOk = app.accounts.some((a) => a.id === app.settings.last_account_id);
  let name = $state(''), kind = $state('expense'), amount = $state(0), bucket = $state('need');
  let source = $state(app.settings.last_source ?? 'gaji');
  let accountId = $state(lastOk ? app.settings.last_account_id : app.accounts[0]?.id);
  let categoryId = $state(null), categories = $state([]);
  let freq = $state('monthly'), nextOn = $state(todayISO());
  let errors = $state({}), error = $state(''), saving = $state(false);

  $effect(() => { let live = true; api.listCategories().then((c) => { if (live) categories = c; }).catch(() => {}); return () => { live = false; }; });

  async function submit() {
    if (saving) return;
    const e = {};
    if (!name.trim()) e.name = 'Nama wajib diisi, misalnya "Uang makan" atau "Gaji".';
    if (!(amount > 0)) e.amount = 'Jumlah harus lebih dari 0.';
    if (!/^\d{4}-\d{2}-\d{2}$/.test(nextOn)) e.date = 'Tanggal mulai tidak valid.';
    errors = e;
    if (Object.keys(e).length) return;
    saving = true; error = '';
    try {
      await api.addRecurring({
        name: name.trim(), kind, amount,
        source: kind === 'income' ? source : null,
        bucket: kind === 'expense' ? bucket : null,
        category_id: kind === 'expense' ? categoryId : null,
        account_id: accountId, freq, next_on: nextOn,
      });
      bump(); closeSheet();
      toast(`Transaksi berulang "${name.trim()}" ditambahkan. Nanti kamu yang mengonfirmasi setiap kali jatuh tempo.`);
    } catch (err) { error = friendly(err); } finally { saving = false; }
  }
</script>

<Sheet title="Tambah transaksi berulang">
  <p class="hint">Untuk uang yang datang atau keluar secara teratur, misalnya gaji bulanan atau uang makan harian. Transaksi ini <strong>tidak dicatat otomatis</strong>: saat jatuh tempo, aplikasi mengingatkan dan <strong>kamu konfirmasi dulu</strong> sebelum dicatat. Jadi tidak ada catatan yang muncul diam-diam.</p>
  <div class="segmented" role="group" aria-label="Jenis transaksi berulang">
    <button type="button" aria-pressed={kind === 'expense'} onclick={() => (kind = 'expense')}>Pengeluaran</button>
    <button type="button" aria-pressed={kind === 'income'} onclick={() => (kind = 'income')}>Pemasukan</button>
  </div>
  <div class="field">
    <label class="field__label" for="rec-name">Nama</label>
    <input id="rec-name" class="input" bind:value={name} maxlength="60" autocomplete="off" placeholder={kind === 'expense' ? 'Misalnya: uang makan' : 'Misalnya: gaji bulanan'} aria-invalid={errors.name ? 'true' : undefined} />
    {#if errors.name}<span class="err"><Icon name="alert" size="icon--sm" />{errors.name}</span>{/if}
  </div>
  <AmountInput id="rec-amount" bind:value={amount} error={errors.amount} />
  {#if kind === 'expense'}
    <div class="field">
      <span class="field__label" id="rec-bucket">Termasuk</span>
      <div class="chips" role="group" aria-labelledby="rec-bucket">
        {#each ['need', 'want'] as b (b)}
          <button type="button" class="chip" aria-pressed={bucket === b} onclick={() => (bucket = b)}>{#if bucket === b}<Icon name="check" size="icon--sm" />{/if}<Icon name={BUCKETS[b].icon} size="icon--sm" />{BUCKETS[b].label}</button>
        {/each}
      </div>
    </div>
  {/if}
  <div class="two-col">
    <div class="field">
      <label class="field__label" for="rec-acct">{kind === 'expense' ? 'Dibayar dari dompet' : 'Masuk ke dompet'}</label>
      <div class="select"><select id="rec-acct" class="input" bind:value={accountId}>{#each app.accounts as a (a.id)}<option value={a.id}>{a.name} · saldo {rp(a.balance)}</option>{/each}</select><Icon name="chevron-down" /></div>
    </div>
    {#if kind === 'income'}
      <div class="field">
        <label class="field__label" for="rec-src">Sumber pemasukan</label>
        <div class="select"><select id="rec-src" class="input" bind:value={source}>{#each SOURCES as s (s.value)}<option value={s.value}>{s.label}</option>{/each}</select><Icon name="chevron-down" /></div>
      </div>
    {:else if categories.length}
      <div class="field">
        <label class="field__label" for="rec-cat">Kategori (opsional)</label>
        <div class="select"><select id="rec-cat" class="input" bind:value={categoryId}><option value={null}>Tanpa kategori</option>{#each categories as c (c.id)}<option value={c.id}>{c.name}</option>{/each}</select><Icon name="chevron-down" /></div>
      </div>
    {/if}
  </div>
  <div class="field">
    <span class="field__label" id="rec-freq">Seberapa sering?</span>
    <div class="chips" role="group" aria-labelledby="rec-freq">
      {#each FREQS as f (f.value)}
        <button type="button" class="chip" aria-pressed={freq === f.value} onclick={() => (freq = f.value)}>{#if freq === f.value}<Icon name="check" size="icon--sm" />{/if}{f.label}</button>
      {/each}
    </div>
  </div>
  <div class="field">
    <label class="field__label" for="rec-date">Mulai jatuh tempo tanggal</label>
    <input id="rec-date" class="input" type="date" bind:value={nextOn} aria-invalid={errors.date ? 'true' : undefined} />
    <span class="hint">Tanggal pertama transaksi ini menunggu konfirmasimu. Setelah dicatat atau dilewati, tanggal berikutnya menyesuaikan frekuensi di atas.</span>
    {#if errors.date}<span class="err"><Icon name="alert" size="icon--sm" />{errors.date}</span>{/if}
  </div>
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  {#snippet footer()}<button type="button" class="btn btn--lg btn--block" aria-busy={saving} onclick={submit}>Tambah transaksi berulang</button>{/snippet}
</Sheet>
