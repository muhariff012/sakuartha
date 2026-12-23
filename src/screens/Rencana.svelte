<script>
  import AppBar from '../components/AppBar.svelte';
  import Segmented from '../components/Segmented.svelte';
  import Icon from '../components/Icon.svelte';
  import Empty from '../components/Empty.svelte';
  import Banner from '../components/Banner.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import KalenderTabungan from './KalenderTabungan.svelte';
  import AyamCelengan from '../components/AyamCelengan.svelte';
  import { api, friendly } from '../lib/api.js';
  import { data, openHelp, bump, refreshAccounts, rencanaTab } from '../lib/state.svelte.js';
  import { go } from '../lib/router.svelte.js';
  import { openSheet, toast, askConfirm } from '../lib/ui.svelte.js';
  import { BUCKETS, sourceLabel } from '../lib/meta.js';
  import { rp, signed, dateShort, thisMonth, todayISO, daysInMonth } from '../lib/format.js';

  let tab = $state(rencanaTab.value), goals = $state([]), bills = $state([]), loaded = $state(false), error = $state('');
  let recurring = $state([]), categories = $state([]);
  let catName = $state(''), catBudget = $state(0), catError = $state(''), addingCat = $state(false);
  $effect(() => { rencanaTab.value = tab; });
  $effect(() => {
    data.version; let live = true;
    Promise.allSettled([api.listGoals(), api.listBills(), api.listRecurring(), api.listCategories()]).then(([g, b, r, c]) => {
      if (!live) return;
      if (g.status === 'fulfilled') goals = g.value;
      if (b.status === 'fulfilled') bills = b.value;
      if (r.status === 'fulfilled') recurring = r.value;
      if (c.status === 'fulfilled') categories = c.value;
      loaded = true;
      error = g.status === 'rejected' ? friendly(g.reason) : b.status === 'rejected' ? friendly(b.reason) : '';
    });
    return () => { live = false; };
  });
  function due(b) {
    const ym = thisMonth(), d = Math.min(b.due_day, daysInMonth(ym)), diff = d - Number(todayISO().slice(8));
    if (!b.is_active) return { cls: '', icon: 'info', text: 'Dijeda' };
    if (b.last_paid_month === ym) return { cls: 'paid', icon: 'ok', text: b.paid_tx_id ? 'Lunas bulan ini, pengeluaran tercatat' : 'Lunas bulan ini, pengeluaran belum tercatat' };
    if (diff < 0) return { cls: 'late', icon: 'alert', text: `Terlambat ${-diff} hari` };
    if (diff === 0) return { cls: 'soon', icon: 'warn', text: 'Jatuh tempo hari ini' };
    if (diff <= 3) return { cls: 'soon', icon: 'warn', text: `Jatuh tempo ${diff} hari lagi` };
    return { cls: '', icon: 'info', text: `Jatuh tempo tanggal ${d}` };
  }
  const totalSaved = $derived(goals.reduce((a, g) => a + g.saved, 0));
  const FREQ = { daily: 'Harian', weekly: 'Mingguan', monthly: 'Bulanan', harian: 'Harian', mingguan: 'Mingguan', bulanan: 'Bulanan' };
  const freqLabel = (f) => FREQ[f] ?? f;
  const recDue = (r) => r.due && r.is_active !== false;
  async function runRec(r) {
    try {
      await api.runRecurring(r.id); await refreshAccounts(); bump();
      toast(`"${r.name}" dicatat sebesar ${rp(r.amount)}. Berikutnya ${freqLabel(r.freq).toLowerCase()} lagi, tetap menunggu konfirmasimu.`);
    } catch (e) { toast(friendly(e)); }
  }
  async function skipRec(r) {
    try {
      await api.skipRecurring(r.id); bump();
      toast(`"${r.name}" dilewati kali ini. Tidak ada yang dicatat; pengingat berikutnya tetap datang.`);
    } catch (e) { toast(friendly(e)); }
  }
  function removeRec(r) {
    askConfirm({
      title: `Hapus transaksi berulang "${r.name}"?`,
      text: 'Pengingatnya berhenti. Transaksi yang sudah pernah kamu catat tidak ikut terhapus.',
      confirmLabel: 'Hapus', danger: true,
      onconfirm: async () => {
        try {
          await api.removeRecurring(r.id); bump();
          toast('Transaksi berulang dihapus.', {
            label: 'Urungkan',
            fn: async () => {
              try {
                await api.addRecurring({ name: r.name, kind: r.kind, amount: r.amount, source: r.source ?? null, bucket: r.bucket ?? null, category_id: r.category_id ?? null, account_id: r.account_id ?? null, freq: r.freq, next_on: r.next_on });
                bump(); toast('Transaksi berulang dikembalikan.');
              } catch (e) { toast(friendly(e)); }
            },
          });
        } catch (e) { toast(friendly(e)); }
      },
    });
  }
  async function addCat() {
    if (addingCat) return;
    if (!catName.trim()) { catError = 'Nama kategori wajib diisi, misalnya "Makan" atau "Transport".'; return; }
    addingCat = true; catError = '';
    try {
      await api.addCategory({ name: catName.trim(), budget_monthly: catBudget });
      catName = ''; catBudget = 0; bump();
      toast(catBudget > 0 ? `Kategori ditambahkan dengan batas ${rp(catBudget)} per bulan.` : 'Kategori ditambahkan tanpa batas bulanan.');
    } catch (e) { catError = friendly(e); } finally { addingCat = false; }
  }
  function removeCat(c) {
    askConfirm({
      title: `Hapus kategori "${c.name}"?`,
      text: 'Kategori hilang dari daftar dan batas bulanannya berhenti. Transaksi yang sudah dicatat tidak ikut terhapus.',
      confirmLabel: 'Hapus', danger: true,
      onconfirm: async () => {
        try {
          await api.removeCategory(c.id); bump();
          toast('Kategori dihapus.', {
            label: 'Urungkan',
            fn: async () => {
              try { await api.addCategory({ name: c.name, budget_monthly: c.budget_monthly }); bump(); toast('Kategori dikembalikan.'); }
              catch (e) { toast(friendly(e)); }
            },
          });
        } catch (e) { toast(friendly(e)); }
      },
    });
  }
  function learn(topic) { openHelp(topic); go('/lainnya'); }
</script>

<AppBar title="Rencana" />
<main class="screen stack">
  <Segmented label="Bagian" bind:value={tab} options={[{ value: 'tujuan', label: 'Tujuan' }, { value: 'tagihan', label: 'Tagihan' }, { value: 'berulang', label: 'Berulang' }, { value: 'kategori', label: 'Kategori' }]} />
  {#if error}<Banner kind="danger" title="Data tidak bisa dimuat" role="alert">{error}</Banner>{/if}
  {#if tab === 'tujuan'}
    <section class="card ayam-card" aria-label="Tabungan ayam celengan">
      <AyamCelengan replay={totalSaved} />
      <div>
        <h2 class="section__title">Ayam celenganmu</h2>
        <p class="hint">Koin masuk setiap kamu menyetor. Terkumpul <strong>{rp(totalSaved)}</strong>{#if goals.length}{' '}di {goals.length} tujuan{/if}.</p>
      </div>
    </section>
    <p class="hint">
      Setoran ke tujuan <strong>mengisi kuota Tabungan</strong> di Beranda dan <strong>mengurangi saldo dompet sumber</strong> — uang berpindah ke tujuan, bukan hilang dan bukan pengeluaran.
      <button type="button" class="btn btn--ghost" onclick={() => learn('tabungan-tujuan')}>Pelajari</button>
    </p>
    {#if loaded && !goals.length}
      <div class="list"><Empty title="Belum ada tujuan" hint="Tambahkan tujuan seperti liburan atau dana darurat. Setoran ke tujuan mengisi kuota Tabunganmu." action="Tambah tujuan" onaction={() => openSheet('goal')} /></div>
    {:else if goals.length}
      <div class="list" data-testid="goals">
        {#each goals as g (g.id)}
          <button type="button" class="quota quota--save {g.pct >= 100 ? 'quota--ok' : 'quota--neutral'}" onclick={() => openSheet('goal', { goal: g })}>
            <span class="quota__head"><span class="row__title">{g.name}</span><span class="quota__left">{Math.min(g.pct, 100)}%</span></span>
            <span class="progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.min(g.pct, 100)} aria-label="Terkumpul {g.pct} persen"><span class="progress__bar" style:--pct={g.pct}></span></span>
            <span class="quota__meta"><span>{rp(g.saved)} dari {rp(g.target_amount)}{#if g.pct < 100} · kurang {rp(g.target_amount - g.saved)}{/if}</span><span class="quota__status">{#if g.pct >= 100}<Icon name="ok" size="icon--sm" />Tercapai{:else if g.target_date}Tenggat {dateShort(g.target_date)}{/if}</span></span>
          </button>
        {/each}
      </div>
      <button type="button" class="btn btn--secondary btn--block" onclick={() => openSheet('goal')}><Icon name="plus" size="icon--sm" />Tambah tujuan</button>
    {/if}
    {#if loaded}<KalenderTabungan {goals} />{/if}
  {:else if tab === 'tagihan'}
    <p class="hint">
      Tagihan adalah pengingat pembayaran berulang. Saat <strong>menandai lunas</strong>, kamu bisa sekaligus mencatatnya sebagai pengeluaran Kebutuhan dari dompet pilihanmu, agar saldo dan kuota ikut berubah.
      <button type="button" class="btn btn--ghost" onclick={() => learn('tagihan-lunas')}>Pelajari</button>
    </p>
    {#if loaded && !bills.length}
      <div class="list"><Empty title="Belum ada tagihan" hint="Catat tagihan berulang seperti listrik atau sewa agar tidak terlewat." action="Tambah tagihan" onaction={() => openSheet('bill')} /></div>
    {:else if bills.length}
      <div class="list" data-testid="bills">
        {#each bills as b (b.id)}
          {@const d = due(b)}
          <button type="button" class="quota bill--{d.cls}" onclick={() => openSheet('bill', { bill: b })}>
            <span class="quota__head"><span class="row__title">{b.name}</span><span class="quota__left">{rp(b.amount)}</span></span>
            <span class="quota__meta"><span>Setiap tanggal {b.due_day}</span><span class="quota__status"><Icon name={d.icon} size="icon--sm" />{d.text}</span></span>
          </button>
        {/each}
      </div>
      <button type="button" class="btn btn--secondary btn--block" onclick={() => openSheet('bill')}><Icon name="plus" size="icon--sm" />Tambah tagihan</button>
    {/if}
  {:else if tab === 'berulang'}
    <section class="stack-8 plan-wide" aria-label="Transaksi berulang">
      <p class="hint">Transaksi berulang adalah pengingat untuk uang yang datang atau keluar teratur, misalnya gaji bulanan atau uang makan harian. <strong>Tidak dicatat otomatis</strong> — saat jatuh tempo, <strong>kamu konfirmasi dulu</strong> dengan tombol "Catat sekarang", atau lewati bila kali ini tidak terjadi.</p>
      {#if loaded && !recurring.length}
        <div class="list"><Empty title="Belum ada transaksi berulang" hint="Tambahkan gaji, uang makan, atau langganan yang teratur. Kamu tetap yang memutuskan setiap kali dicatat." action="Tambah transaksi berulang" onaction={() => openSheet('recurring')} /></div>
      {:else if recurring.length}
        <div class="list" data-testid="recurring">
          {#each recurring as r (r.id)}
            <div class="quota {recDue(r) ? 'quota--warn' : ''}">
              <span class="quota__head"><span class="row__title">{r.name}</span><span class="quota__left {r.kind === 'income' ? 'money--income' : 'money--expense'}">{signed(r.kind, r.amount)}</span></span>
              <span class="quota__meta">
                <span>{freqLabel(r.freq)} · {r.kind === 'income' ? `Pemasukan · ${sourceLabel(r.source)}` : `Pengeluaran · ${BUCKETS[r.bucket]?.label ?? ''}`}{r.category_name ? ` · ${r.category_name}` : ''}{r.account_name ? ` · ${r.account_name}` : ''}</span>
                <span class="quota__status">{#if r.is_active === false}<Icon name="info" size="icon--sm" />Dijeda{:else if recDue(r)}<Icon name="warn" size="icon--sm" />Menunggu konfirmasimu · jatuh tempo {dateShort(r.next_on)}{:else}<Icon name="calendar" size="icon--sm" />Berikutnya {dateShort(r.next_on)}{/if}</span>
              </span>
              <span class="plan-actions">
                {#if recDue(r)}
                  <button type="button" class="btn" onclick={() => runRec(r)}><Icon name="check" size="icon--sm" />Catat sekarang</button>
                  <button type="button" class="btn btn--secondary" onclick={() => skipRec(r)}>Lewati</button>
                {/if}
                <button type="button" class="btn btn--ghost" onclick={() => removeRec(r)}><Icon name="trash" size="icon--sm" />Hapus</button>
              </span>
            </div>
          {/each}
        </div>
        <button type="button" class="btn btn--secondary btn--block" onclick={() => openSheet('recurring')}><Icon name="plus" size="icon--sm" />Tambah transaksi berulang</button>
      {/if}
    </section>
  {:else}
    <section class="stack-8 plan-wide" aria-label="Kategori dan anggaran">
      <p class="hint">Kategori mengelompokkan pengeluaran, misalnya Makan, Transport, atau Hiburan — dipilih saat kamu mencatat transaksi. Kamu juga bisa memberi <strong>batas anggaran per bulan</strong> untuk tiap kategori; aplikasi menunjukkan sudah terpakai berapa dan memperingatkan bila lewat batas. Lewat batas tidak dilarang, ini hanya pengingat. Isi batas <strong>0</strong> bila tidak mau dibatasi.</p>
      {#if loaded && !categories.length}
        <div class="list"><Empty title="Belum ada kategori" hint="Buat kategori pertama di bawah, misalnya Makan dengan batas Rp1.500.000 per bulan." /></div>
      {:else if categories.length}
        <div class="list" data-testid="categories">
          {#each categories as c (c.id)}
            {@const over = c.budget_monthly > 0 && c.spent_month > c.budget_monthly}
            <div class="quota {over ? 'quota--over' : c.budget_monthly > 0 && c.pct >= 80 ? 'quota--warn' : ''}">
              <span class="quota__head"><span class="row__title">{c.name}</span><span class="quota__left">{c.budget_monthly > 0 ? `${Math.round(c.pct)}%` : 'Tanpa batas'}</span></span>
              {#if c.budget_monthly > 0}
                <span class="progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.min(Math.round(c.pct), 100)} aria-label="Terpakai {Math.round(c.pct)} persen dari batas {c.name}"><span class="progress__bar" style:--pct={c.pct}></span></span>
              {/if}
              <span class="quota__meta">
                <span>{#if c.budget_monthly > 0}Terpakai {rp(c.spent_month)} dari {rp(c.budget_monthly)} bulan ini{:else}Terpakai {rp(c.spent_month)} bulan ini{/if}</span>
                <span class="quota__status">{#if over}<Icon name="alert" size="icon--sm" />Lewat batas sebesar {rp(c.spent_month - c.budget_monthly)}{:else if c.budget_monthly > 0}<Icon name="ok" size="icon--sm" />Sisa {rp(c.budget_monthly - c.spent_month)}{/if}</span>
              </span>
              <span class="plan-actions">
                <button type="button" class="btn btn--ghost" onclick={() => removeCat(c)}><Icon name="trash" size="icon--sm" />Hapus kategori</button>
              </span>
            </div>
          {/each}
        </div>
      {/if}
      <section class="card stack-8" aria-label="Tambah kategori">
        <div class="section__title">Tambah kategori</div>
        <div class="field">
          <label class="field__label" for="cat-name">Nama kategori</label>
          <input id="cat-name" class="input" bind:value={catName} maxlength="40" autocomplete="off" placeholder="Misalnya: Makan" />
        </div>
        <AmountInput id="cat-budget" bind:value={catBudget} label="Batas pengeluaran per bulan" />
        <p class="hint">Isi 0 bila kategori ini tidak mau dibatasi — kamu tetap bisa melihat total terpakainya tiap bulan.</p>
        {#if catError}<span class="err" role="alert"><Icon name="alert" size="icon--sm" />{catError}</span>{/if}
        <button type="button" class="btn btn--block" aria-busy={addingCat} onclick={addCat}><Icon name="plus" size="icon--sm" />Tambah kategori</button>
      </section>
    </section>
  {/if}
</main>

<style>
  .plan-wide { grid-column: 1 / -1; }
  .plan-actions { display: flex; flex-wrap: wrap; gap: var(--space-8); }
  .plan-actions .btn { flex: 1 1 auto; }
</style>
