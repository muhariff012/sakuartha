<script>
  import AppBar from '../components/AppBar.svelte';
  import Segmented from '../components/Segmented.svelte';
  import TxRow from '../components/TxRow.svelte';
  import Empty from '../components/Empty.svelte';
  import Banner from '../components/Banner.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, data } from '../lib/state.svelte.js';
  import { openSheet, toast } from '../lib/ui.svelte.js';
  import { saveBytes, stamp } from '../lib/files.js';
  import { rp, dateLabel, rangeOf, thisWeek, thisMonth, todayISO, weekLabel, monthLabel } from '../lib/format.js';

  let qInput = $state(''), q = $state(''), kind = $state('all'), bucket = $state('all');
  let month = $state(''), accountId = $state(null), categoryId = $state(null), categories = $state([]);
  // Saringan periode cepat: minggu/bulan/tahun berjalan (rentang tanggal ke backend).
  let preset = $state('all'); // all | mingguan | bulanan | tahunan
  const presetRange = $derived(
    preset === 'mingguan' ? rangeOf('mingguan', thisWeek())
    : preset === 'bulanan' ? rangeOf('bulanan', thisMonth())
    : preset === 'tahunan' ? rangeOf('tahunan', todayISO().slice(0, 4))
    : null);
  const presetLabel = $derived(
    preset === 'mingguan' ? `Minggu ini (${weekLabel(thisWeek())})`
    : preset === 'bulanan' ? `Bulan ini (${monthLabel(thisMonth())})`
    : preset === 'tahunan' ? `Tahun ini (${todayISO().slice(0, 4)})` : 'Semua periode');
  function setPreset(v) { preset = v; if (v !== 'all') month = ''; }
  $effect(() => { data.version; let live = true; api.listCategories().then((c) => { if (live) categories = c; }).catch(() => {}); return () => { live = false; }; });
  const hasFilter = $derived(Boolean(q || kind !== 'all' || bucket !== 'all' || month || preset !== 'all' || accountId || categoryId));
  function clearFilters() { qInput = ''; q = ''; kind = 'all'; bucket = 'all'; month = ''; preset = 'all'; accountId = null; categoryId = null; }
  let items = $state([]), next = $state(null), totals = $state(null), loaded = $state(false), error = $state('');
  $effect(() => { const v = qInput; const t = setTimeout(() => { q = v.trim(); }, 250); return () => clearTimeout(t); });
  const filter = () => ({ q: q || undefined, kind: kind === 'all' ? undefined : kind, bucket: bucket === 'all' ? undefined : bucket,
    month: month || undefined, from: presetRange?.from, to: presetRange?.to,
    account_id: accountId ?? undefined, category_id: categoryId ?? undefined, limit: 50 });
  $effect(() => {
    data.version; const f = filter(); let live = true;
    api.listTransactions(f).then((p) => { if (live) { items = p.items; next = p.next_cursor; totals = p.totals; loaded = true; error = ''; } }).catch((e) => { if (live) error = friendly(e); });
    return () => { live = false; };
  });
  async function more() {
    try { const p = await api.listTransactions({ ...filter(), cursor: next }); items = items.concat(p.items); next = p.next_cursor; } catch (e) { error = friendly(e); }
  }
  const groups = $derived.by(() => {
    const g = [];
    for (const t of items) { const last = g[g.length - 1]; if (last && last.date === t.occurred_on) last.items.push(t); else g.push({ date: t.occurred_on, items: [t] }); }
    return g;
  });
  const setKind = (v) => { kind = v; if (v === 'income') bucket = 'all'; };
  const setBucket = (v) => { bucket = v; if (v !== 'all') kind = 'expense'; };
  async function exportExcel() {
    const range = presetRange ?? (month ? rangeOf('bulanan', month) : {});
    try { const out = await api.exportExcel(range); if (await saveBytes(`sakuartha-${stamp()}.xlsx`, out.base64, 'xlsx', 'Excel')) toast(`${out.rows} transaksi (${month ? monthLabel(month) : presetLabel}) diekspor ke Excel.`); } catch (e) { toast(friendly(e)); }
  }
</script>

<AppBar title="Riwayat" actions={[{ label: 'Unduh Excel', icon: 'file-down', onclick: exportExcel }]} />
<main class="screen stack">
  {#if error}<Banner kind="danger" title="Data tidak bisa dimuat" role="alert">{error}</Banner>{/if}
  {#if totals}
    <div class="stats stats--2">
      <div class="stat"><span class="stat__label"><Icon name="income" size="icon--sm" />Pemasukan</span><span class="stat__value money--income" data-testid="h-income">{rp(totals.income)}</span></div>
      <div class="stat"><span class="stat__label"><Icon name="expense" size="icon--sm" />Pengeluaran</span><span class="stat__value money--expense" data-testid="h-expense">{rp(totals.expense)}</span></div>
    </div>
  {/if}
  <div class="input-icon"><Icon name="search" /><input class="input" type="search" placeholder="Cari nama transaksi" aria-label="Cari nama transaksi" bind:value={qInput} /></div>
  <Segmented label="Jenis" value={kind} onchange={setKind} options={[{ value: 'all', label: 'Semua' }, { value: 'income', label: 'Pemasukan' }, { value: 'expense', label: 'Pengeluaran' }]} />
  <div class="chips" role="group" aria-label="Kebutuhan atau Keinginan">
    {#each [['all', 'Semua kelompok'], ['need', 'Kebutuhan'], ['want', 'Keinginan']] as [v, l] (v)}
      <button type="button" class="chip" aria-pressed={bucket === v} onclick={() => setBucket(v)}>{#if bucket === v}<Icon name="check" size="icon--sm" />{/if}{l}</button>
    {/each}
  </div>
  <div class="field">
    <span class="field__label" id="hist-period">Periode</span>
    <div class="chips" role="group" aria-labelledby="hist-period">
      {#each [['all', 'Semua'], ['mingguan', 'Minggu ini'], ['bulanan', 'Bulan ini'], ['tahunan', 'Tahun ini']] as [v, l] (v)}
        <button type="button" class="chip" aria-pressed={preset === v} onclick={() => setPreset(v)}>{#if preset === v}<Icon name="check" size="icon--sm" />{/if}{l}</button>
      {/each}
    </div>
    <span class="hint">Menampilkan: {month ? monthLabel(month) : presetLabel}. Unduh Excel mengikuti periode ini.</span>
  </div>
  <div class="field">
    <label class="field__label" for="hist-month">Atau pilih bulan tertentu</label>
    <input id="hist-month" class="input" type="month" bind:value={month} onchange={() => { if (month) preset = 'all'; }} />
    <span class="hint">Kosongkan untuk memakai saringan periode di atas.</span>
  </div>
  <div class="two-col">
    <div class="field">
      <label class="field__label" for="hist-acct">Dompet</label>
      <div class="select"><select id="hist-acct" class="input" bind:value={accountId}><option value={null}>Semua dompet</option>{#each app.accounts as a (a.id)}<option value={a.id}>{a.name}</option>{/each}</select><Icon name="chevron-down" /></div>
    </div>
    <div class="field">
      <label class="field__label" for="hist-cat">Kategori</label>
      <div class="select"><select id="hist-cat" class="input" bind:value={categoryId}><option value={null}>Semua kategori</option>{#each categories as c (c.id)}<option value={c.id}>{c.name}</option>{/each}</select><Icon name="chevron-down" /></div>
    </div>
  </div>
  {#if hasFilter}
    <div class="between">
      <p class="hint" data-testid="hist-count">{items.length} transaksi ditemukan{#if next} (masih ada lagi di bawah){/if}.</p>
      <button type="button" class="btn btn--secondary" onclick={clearFilters}><Icon name="x" size="icon--sm" />Hapus saringan</button>
    </div>
  {/if}
  {#if loaded && !items.length}
    <div class="list">
      {#if hasFilter}<Empty title="Tidak ada yang cocok" hint="Ubah kata kunci atau saringan untuk melihat transaksi lain, atau hapus saringan untuk melihat semuanya." action="Hapus saringan" onaction={clearFilters} />
      {:else}<Empty title="Belum ada transaksi" hint="Catat pengeluaran atau pemasukan pertama Anda; ringkasan akan muncul di sini." action="Catat transaksi" onaction={() => openSheet('catat')} />{/if}
    </div>
  {/if}
  {#each groups as g, i (g.date)}
    <section class="group">
      <h2 class="group__title">{dateLabel(g.date)}{#if !(next && i === groups.length - 1)} · {g.items.length} transaksi{/if}</h2>
      <div class="list">{#each g.items as tx (tx.id)}<TxRow {tx} onclick={() => openSheet('aksi', { tx })} />{/each}</div>
    </section>
  {/each}
  {#if next}<div class="more"><button type="button" class="btn btn--secondary" onclick={more}>Muat lebih banyak</button></div>{/if}
</main>
