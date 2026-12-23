<script>
  import AppBar from '../components/AppBar.svelte';
  import Segmented from '../components/Segmented.svelte';
  import MonthNav from '../components/MonthNav.svelte';
  import LineChart from '../components/LineChart.svelte';
  import BarChart from '../components/BarChart.svelte';
  import Donut from '../components/Donut.svelte';
  import CountUp from '../components/CountUp.svelte';
  import Tag from '../components/Tag.svelte';
  import Icon from '../components/Icon.svelte';
  import Empty from '../components/Empty.svelte';
  import Banner from '../components/Banner.svelte';
  import { api, friendly } from '../lib/api.js';
  import { data } from '../lib/state.svelte.js';
  import { go } from '../lib/router.svelte.js';
  import { toast } from '../lib/ui.svelte.js';
  import { saveBytes } from '../lib/files.js';
  import { sourceLabel } from '../lib/meta.js';
  import { rp, compact, thisMonth, addMonths, monthLabel, rangeOf, thisWeek, addWeeks, weekLabel, dateShort } from '../lib/format.js';
  import { healthScore, insights } from '../lib/wawasan.js';

  let period = $state('bulanan'), month = $state(thisMonth()), week = $state(thisWeek()), report = $state(null), error = $state('');
  let home = $state(null), prevHome = $state(null), prevReport = $state(null), monthReport = $state(null);
  let bills = $state([]), categories = $state([]), goals = $state([]);
  const ref = $derived(period === 'mingguan' ? week : period === 'tahunan' ? month.slice(0, 4) : month);
  const label = $derived(period === 'mingguan' ? weekLabel(week) : period === 'tahunan' ? month.slice(0, 4) : monthLabel(month));
  const navWord = $derived(period === 'mingguan' ? 'Minggu' : period === 'tahunan' ? 'Tahun' : 'Bulan');
  const step = (n) => {
    if (period === 'mingguan') { week = addWeeks(week, n); month = week.slice(0, 7); }
    else month = addMonths(month, period === 'tahunan' ? 12 * n : n);
  };
  $effect(() => {
    data.version; const p = period, r = ref, m = month; let live = true;
    api.getReport(p, r).then((x) => { if (live) { report = x; error = ''; } }).catch((e) => { if (live) error = friendly(e); });
    api.getHome(m).then((h) => { if (live) home = h; }).catch(() => {});
    api.getHome(addMonths(m, -1)).then((h) => { if (live) prevHome = h; }).catch(() => {});
    api.getReport('bulanan', m).then((x) => { if (live) monthReport = x; }).catch(() => {});
    api.getReport('bulanan', addMonths(m, -1)).then((x) => { if (live) prevReport = x; }).catch(() => {});
    api.listBills().then((b) => { if (live) bills = b; }).catch(() => {});
    api.listCategories().then((c) => { if (live) categories = c; }).catch(() => {});
    api.listGoals().then((g) => { if (live) goals = g; }).catch(() => {});
    return () => { live = false; };
  });
  const empty = $derived(report && report.income === 0 && report.expense === 0);
  const chartLabel = $derived(report ? 'Pemasukan dan pengeluaran. ' + report.series.map((p) => `${p.label}: masuk ${compact(p.income)}, keluar ${compact(p.expense)}`).join('. ') : '');
  const sources = $derived(report ? report.by_source.filter((s) => s.income > 0) : []);
  const chartSeries = $derived(report ? [...report.series].sort((a, b) => a.key.localeCompare(b.key, undefined, { numeric: true })) : []);
  async function exportExcel() {
    try { const out = await api.exportExcel(rangeOf(period, ref)); if (await saveBytes(`laporan-sakuartha-${period}-${ref}.xlsx`, out.base64, 'xlsx', 'Excel')) toast(`${out.rows} transaksi periode ${label} diekspor ke Excel.`); } catch (e) { toast(friendly(e)); }
  }

  const billsPaid = $derived(bills.filter((b) => b.last_paid_month === month).length);
  const scoreOf = (h, r) => (h && r ? healthScore({
    income: r.income, expense: r.expense, saved: h.saved_this_month,
    saveTarget: h.quotas?.save.limit ?? 0,
    needOver: h.quotas ? Math.max(0, -h.quotas.need.left) : 0,
    wantOver: h.quotas ? Math.max(0, -h.quotas.want.left) : 0,
    billsTotal: bills.length, billsPaid,
  }) : null);
  const score = $derived(scoreOf(home, monthReport)); // skor selalu bulanan, ringkasan/diagram mengikuti periode terpilih
  const prevScore = $derived(scoreOf(prevHome, prevReport));
  const scoreDelta = $derived(score && prevScore ? score.total - prevScore.total : null);
  const RING_C = 2 * Math.PI * 34;

  const DONUT_COLORS = ['#01796F', '#5c6b66', '#02a08d', '#93a69e', '#b9cdc4', '#9fd8c3', '#5c6672'];
  const catItems = $derived.by(() => {
    const spent = categories.filter((c) => c.spent_month > 0).sort((a, b) => b.spent_month - a.spent_month);
    const top = spent.slice(0, 5).map((c, i) => ({ name: c.name, amount: c.spent_month, color: DONUT_COLORS[i] }));
    const rest = spent.slice(5).reduce((a, c) => a + c.spent_month, 0);
    if (rest > 0) top.push({ name: 'Lainnya', amount: rest, color: DONUT_COLORS[6] });
    return top;
  });
  const goalSaved = $derived(goals.reduce((a, g) => a + g.saved, 0));
  const goalTarget = $derived(goals.reduce((a, g) => a + g.target_amount, 0));
  const goalPct = $derived(goalTarget > 0 ? Math.min(100, Math.round((goalSaved / goalTarget) * 100)) : 0);
  const wawasan = $derived(home && report ? insights({
    income: report.income, expense: report.expense, saved: home.saved_this_month,
    saveTarget: home.quotas?.save.limit ?? 0,
    topCategory: catItems[0] ? { name: catItems[0].name, amount: catItems[0].amount } : null,
    wantOver: home.quotas ? Math.max(0, -home.quotas.want.left) : 0,
    needOver: home.quotas ? Math.max(0, -home.quotas.need.left) : 0,
    billsDue: bills.length - billsPaid,
  }, (n) => rp(n)) : []);
</script>

<AppBar title="Wawasan" actions={[{ label: 'Unduh Excel', icon: 'file-down', onclick: exportExcel }]} />
<main class="screen stack">
  <div class="fm-greet rise" style="--d:0ms">
    <p>Memahami uangmu membantu mengambil keputusan. Semua dihitung di perangkat ini, tanpa AI.</p>
  </div>
  <Segmented label="Periode" bind:value={period} options={[{ value: 'mingguan', label: 'Mingguan' }, { value: 'bulanan', label: 'Bulanan' }, { value: 'tahunan', label: 'Tahunan' }]} />
  <MonthNav {label} prevLabel="{navWord} sebelumnya" nextLabel="{navWord} berikutnya" onprev={() => step(-1)} onnext={() => step(1)} />
  <p class="hint">Menampilkan periode <strong>{period}</strong>: {label}. Ringkasan, diagram, dan tombol Unduh Excel mengikuti periode ini.</p>
  {#if error}<Banner kind="danger" title="Data tidak bisa dimuat" role="alert">{error}</Banner>{/if}
  {#if report}
    <!-- Skor kesehatan keuangan -->
    <section class="fm-health rise" style="--d:80ms" aria-label="Skor kesehatan keuangan">
      <div class="fm-health__main">
        <span class="fm-health__label">Skor kesehatan keuangan</span>
        {#if score}
          <span class="fm-health__score"><CountUp value={score.total} plain /><small>/100</small></span>
          <span class="fm-health__verdict">{score.label}
            {#if scoreDelta !== null && scoreDelta !== 0}
              · {scoreDelta > 0 ? 'naik' : 'turun'} {Math.abs(scoreDelta)} poin dari bulan lalu
            {/if}
          </span>
        {:else}
          <span class="fm-health__score">—</span>
          <span class="fm-health__verdict">Catat pemasukan dan pengeluaran dulu, skor akan muncul di sini.</span>
        {/if}
      </div>
      {#if score}
        <svg class="fm-ring" viewBox="0 0 88 88" role="img" aria-label="Skor {score.total} dari 100, {score.label}">
          <circle class="fm-ring__track" cx="44" cy="44" r="34" />
          <circle class="fm-ring__value" cx="44" cy="44" r="34"
            stroke-dasharray="{(score.total / 100) * RING_C} {RING_C}" />
          <path class="fm-ring__heart" transform="rotate(90 44 44) translate(32.5 32.5) scale(.96)" d="M12 20.5C7 16.5 3.5 13.3 3.5 9.6 3.5 7 5.5 5 8 5c1.6 0 3.1.9 4 2.2C12.9 5.9 14.4 5 16 5c2.5 0 4.5 2 4.5 4.6 0 3.7-3.5 6.9-8.5 10.9Z" />
        </svg>
      {/if}
    </section>
    {#if score}
      <details class="card fm-card fm-how rise" style="--d:140ms">
        <summary>Cara skor ini dihitung</summary>
        <ul class="fm-parts">
          {#each score.parts as p (p.key)}
            <li><span>{p.label}</span><span class="fm-parts__bar"><i style="width:{(p.score / p.max) * 100}%"></i></span><strong>{p.score}/{p.max}</strong></li>
          {/each}
        </ul>
        <p class="hint">Arus kas membandingkan pemasukan dan pengeluaran. Tabungan membandingkan setoranmu dengan target kuota Tabungan. Kuota berkurang bila Kebutuhan atau Keinginan lewat batas. Tagihan menghitung yang sudah lunas bulan ini. Skor hanya ringkasan tampilan, bukan nasihat keuangan.</p>
      </details>
    {/if}

    <section class="card hero rise" style="--d:200ms" aria-label="Selisih">
      <div class="hero__label"><span>Selisih pemasukan dan pengeluaran</span>{#if report.net >= 0}<Tag kind="pos" label="Surplus" icon="up" />{:else}<Tag kind="neg" label="Defisit" icon="down" />{/if}</div>
      <div class="hero__amount" class:hero__amount--pos={report.net > 0} class:hero__amount--neg={report.net < 0} data-testid="r-net">{rp(report.net, { sign: true })}</div>
    </section>
    <div class="stats stats--2">
      <div class="stat"><span class="stat__label"><Icon name="income" size="icon--sm" />Masuk</span><span class="stat__value money--income" data-testid="r-income">{rp(report.income)}</span></div>
      <div class="stat"><span class="stat__label"><Icon name="expense" size="icon--sm" />Keluar</span><span class="stat__value fm-expense" data-testid="r-expense">{rp(report.expense)}</span></div>
    </div>
    {#if empty}
      <div class="list"><Empty title="Belum ada data" hint="Belum ada transaksi pada periode ini." /></div>
    {:else}
      <section class="card fm-card rise" style="--d:260ms" aria-label="Batang pemasukan dan pengeluaran">
        <div class="section"><h2 class="section__title">Pemasukan vs pengeluaran</h2></div>
        <BarChart series={chartSeries} label={chartLabel} />
      </section>
      <div class="fm-duo rise" style="--d:320ms">
        <section class="card fm-card" aria-label="Pengeluaran per kategori">
          <div class="section"><h2 class="section__title">Pengeluaran per kategori{period === 'bulanan' ? '' : ' (bulan ini)'}</h2></div>
          {#if catItems.length}
            <Donut items={catItems} centerValue={compact(catItems.reduce((a, i) => a + i.amount, 0))} centerLabel="total"
                   label="Pengeluaran per kategori: {catItems.map((i) => `${i.name} ${rp(i.amount)}`).join(', ')}" />
          {:else}<p class="hint">Belum ada pengeluaran berkategori bulan ini.</p>{/if}
        </section>
        <section class="card fm-card" aria-label="Progres tabungan">
          <div class="section"><h2 class="section__title">Progres tabungan</h2></div>
          {#if goalTarget > 0}
            <p class="fm-goal"><strong>{rp(goalSaved)}</strong> terkumpul dari target {rp(goalTarget)}</p>
            <div class="progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={goalPct} aria-label="Tabungan tercapai {goalPct} persen">
              <div class="progress__bar fm-goal__bar" style:--pct={goalPct}></div>
            </div>
            <p class="hint">{goalPct}% tercapai{#if home?.saved_this_month > 0} · bulan ini disisihkan {rp(home.saved_this_month)}{/if}</p>
          {:else}
            <p class="hint">Belum ada tujuan tabungan. Buat tujuan pertamamu di Rencana, ayam celengannya menunggu di sana.</p>
          {/if}
          <button type="button" class="btn btn--ghost" onclick={() => go('/rencana')}>Buka tujuan tabungan<Icon name="chevron-right" size="icon--sm" /></button>
        </section>
      </div>
      <section class="card fm-card rise" style="--d:380ms" aria-label="Diagram garis pemasukan dan pengeluaran">
        <h2 class="section__title">Garis pemasukan vs pengeluaran</h2>
        <LineChart series={chartSeries} label={chartLabel} />
      </section>
      {#if wawasan.length}
        <section class="rise" style="--d:440ms" aria-label="Wawasan untukmu">
          <div class="section"><h2 class="section__title">Wawasan untukmu</h2></div>
          <div class="quick-list">
            {#each wawasan as w (w.title)}
              <div class="quick-row fm-insight-row">
                <span class="quick-row__icon"><Icon name={w.icon} /></span>
                <span class="quick-row__text"><span class="quick-row__title">{w.title}</span><span class="quick-row__sub fm-insight-row__body">{w.body}</span></span>
              </div>
            {/each}
          </div>
        </section>
      {/if}
      {#if period === 'mingguan'}
        <section><div class="section"><h2 class="section__title">Per hari</h2></div>
          <div class="list">{#each report.series as p (p.key)}
            <div class="day-row"><span class="day-row__num">{p.label} · {dateShort(p.key)}</span><span class="hint">{p.income ? 'Masuk' : ''}{p.income && p.expense ? ' · ' : ''}{p.expense ? 'Keluar' : ''}</span>
              <span class="day-row__vals">{#if p.income}<span class="money--income">+{rp(p.income)}</span>{/if}{#if p.expense}<span class="fm-expense">−{rp(p.expense)}</span>{/if}</span></div>
          {/each}</div></section>
      {/if}
      {#if sources.length}
        <section><div class="section"><h2 class="section__title">Per sumber penghasilan</h2></div>
          <div class="list" data-testid="sources">{#each sources as s, i (s.source)}
            {@const pct = Math.round((s.income * 100) / report.income)}
            <div class="src src-{(i % 6) + 1}"><div class="src__head"><span class="row__title">{sourceLabel(s.source)}</span><span class="money t-sm">{rp(s.income)}</span></div>
              <div class="progress"><div class="progress__bar" style:--pct={pct}></div></div><span class="t-xs muted">{pct}% dari pemasukan</span></div>
          {/each}</div></section>
      {/if}
    {/if}
  {/if}
</main>
