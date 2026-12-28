<script>
  import MonthNav from '../components/MonthNav.svelte';
  import Quota from '../components/Quota.svelte';
  import TxRow from '../components/TxRow.svelte';
  import Tag from '../components/Tag.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import Empty from '../components/Empty.svelte';
  import Donut from '../components/Donut.svelte';
  import CountUp from '../components/CountUp.svelte';
  import logo from '../assets/logo.svg';
  import DompetArt from '../components/DompetArt.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, data, openHelp, fireSystemNotices, rencanaTab } from '../lib/state.svelte.js';
  import { go } from '../lib/router.svelte.js';
  import { openSheet } from '../lib/ui.svelte.js';
  import { rp, compact, thisMonth, addMonths, monthLabel, todayISO, daysInMonth } from '../lib/format.js';
  import { insights } from '../lib/wawasan.js';

  let month = $state(thisMonth()), home = $state(null), error = $state('');
  let daily = $state([]), bills = $state([]), categories = $state([]);
  $effect(() => {
    data.version; const m = month; let live = true;
    api.getHome(m).then((h) => {
      if (!live) return;
      home = h; error = '';
      fireSystemNotices(h.notices);
    }).catch((e) => { if (live) error = friendly(e); });
    api.getReport('harian', m).then((r) => { if (live) daily = [...r.series].sort((a, b) => a.key.localeCompare(b.key)); }).catch(() => {});
    api.listBills().then((b) => { if (live) bills = b; }).catch(() => {});
    api.listCategories().then((c) => { if (live) categories = c; }).catch(() => {});
    return () => { live = false; };
  });
  let dueRecurring = $state(0);
  $effect(() => {
    data.version; let live = true;
    api.listRecurring().then((r) => { if (live) dueRecurring = r.filter((x) => x.due && x.is_active !== false).length; }).catch(() => {});
    return () => { live = false; };
  });
  function openRecurring() { rencanaTab.value = 'berulang'; go('/rencana'); }
  const name = $derived(app.settings.user_name);
  const hour = new Date().getHours();
  const greet = hour < 11 ? 'Selamat pagi' : hour < 15 ? 'Selamat siang' : hour < 19 ? 'Selamat sore' : 'Selamat malam';
  const negativeWallets = $derived(app.accounts.filter((a) => a.balance < 0));
  const noticeIcon = (kind) => (kind === 'bill' ? 'bell' : kind === 'quota' ? 'percent' : 'download');
  function learn(topic) { openHelp(topic); go('/lainnya'); }

  // Sparkline saldo: arus kas kumulatif harian bulan ini.
  const spark = $derived.by(() => {
    if (daily.length < 2) return '';
    let acc = 0; const pts = daily.map((p) => (acc += p.income - p.expense));
    const lo = Math.min(0, ...pts), hi = Math.max(0, ...pts), span = hi - lo || 1;
    return pts.map((v, i) => `${i ? 'L' : 'M'}${((i / (pts.length - 1)) * 260).toFixed(1)},${(44 - ((v - lo) / span) * 38).toFixed(1)}`).join(' ');
  });
  const changePct = $derived.by(() => {
    if (!home) return null;
    const before = home.total_balance - home.net;
    return before > 0 ? (home.net / before) * 100 : null;
  });

  // Tagihan mendatang bulan ini yang belum lunas, terdekat dulu.
  const upcoming = $derived.by(() => {
    const ym = thisMonth(), today = Number(todayISO().slice(8));
    return bills
      .filter((b) => b.last_paid_month !== ym)
      .map((b) => ({ ...b, day: Math.min(b.due_day, daysInMonth(ym)) }))
      .sort((a, b) => a.day - b.day)
      .slice(0, 3)
      .map((b) => ({ ...b, when: b.day < today ? `Terlewat, tgl ${b.day}` : b.day === today ? 'Hari ini' : `Tgl ${b.day}` }));
  });
  const billsDue = $derived(bills.filter((b) => b.last_paid_month !== thisMonth()).length);

  // Donut kategori: turunan biru-hijau saja, bukan pelangi.
  const DONUT_COLORS = ['#01796F', '#5c6b66', '#02a08d', '#93a69e', '#b9cdc4', '#9fd8c3', '#5c6672'];
  const catItems = $derived.by(() => {
    const spent = categories.filter((c) => c.spent_month > 0).sort((a, b) => b.spent_month - a.spent_month);
    if (spent.length) {
      const top = spent.slice(0, 5).map((c, i) => ({ name: c.name, amount: c.spent_month, color: DONUT_COLORS[i] }));
      const rest = spent.slice(5).reduce((a, c) => a + c.spent_month, 0);
      if (rest > 0) top.push({ name: 'Lainnya', amount: rest, color: DONUT_COLORS[6] });
      return top;
    }
    if (home?.quotas) return [
      { name: 'Kebutuhan', amount: home.quotas.need.used, color: '#5c6b66' },
      { name: 'Keinginan', amount: home.quotas.want.used, color: '#02a08d' },
    ].filter((i) => i.amount > 0);
    return [];
  });

  const topInsight = $derived.by(() => {
    if (!home) return null;
    const top = catItems[0] ? { name: catItems[0].name, amount: catItems[0].amount } : null;
    return insights({
      income: home.income, expense: home.expense, saved: home.saved_this_month,
      saveTarget: home.quotas?.save.limit ?? 0, topCategory: top,
      wantOver: home.quotas ? Math.max(0, -home.quotas.want.left) : 0,
      needOver: home.quotas ? Math.max(0, -home.quotas.need.left) : 0,
      billsDue,
    }, (n) => rp(n))[0];
  });

  const quick = [
    { icon: 'list', title: 'Riwayat transaksi', sub: 'Cari dan saring semua catatanmu', onclick: () => go('/riwayat') },
    { icon: 'piggy', title: 'Tujuan tabungan', sub: 'Target, setoran, dan ayam celengan', onclick: () => go('/rencana') },
    { icon: 'calendar', title: 'Kalender tabungan', sub: 'Lihat setoran per tanggal', onclick: () => go('/rencana') },
    { icon: 'chart', title: 'Wawasan', sub: 'Skor kesehatan dan grafik keuanganmu', onclick: () => go('/laporan') },
    { icon: 'bell', title: 'Pengingat', sub: 'Tagihan, kuota, dan cadangan', onclick: () => go('/lainnya/pengaturan') },
    { icon: 'download', title: 'Backup', sub: 'Cadangkan dan pulihkan data', onclick: () => go('/lainnya/cadangan') },
  ];
</script>

<main class="screen stack home-screen">
  <!-- Kepala bersih ala referensi: merek kiri, lonceng kanan -->
  <header class="fm-top rise" style="--d:0ms">
    <span class="fm-brand"><img src={logo} alt="" width="26" height="26" />SakuArtha</span>
    <span class="fm-top__actions">
      <button type="button" class="fm-bell" aria-label="Pengingat dan pengaturan" onclick={() => go('/lainnya/pengaturan')}>
        <Icon name="bell" />
        {#if home?.notices?.length}<span class="fm-bell__dot" aria-hidden="true"></span>{/if}
      </button>
      <button type="button" class="fm-avatar" aria-label="Buka profil" onclick={() => go('/lainnya/profil')}>
        {#if app.settings.profile_photo}<img src={app.settings.profile_photo} alt="" />
        {:else if name.trim()}<span aria-hidden="true">{name.trim()[0].toUpperCase()}</span>{:else}<Icon name="wallet" size="icon--sm" />{/if}
      </button>
    </span>
  </header>
  <div class="fm-greet rise" style="--d:60ms">
    <h1>{greet}{name ? `, ${name}` : ''}</h1>
    <p>{app.settings.motto?.trim() || 'Uangmu lebih rapi setiap hari. Semua offline di perangkat ini.'}</p>
  </div>

  {#if error}<Banner kind="danger" title="Data tidak bisa dimuat" role="alert">{error}</Banner>{/if}
  {#if home}
    <!-- Kartu saldo gradasi hijau + sparkline + dompet animasi -->
    <section class="fm-balance rise" style="--d:120ms" aria-label="Saldo semua dompet">
      <div class="fm-balance__main">
        <span class="fm-balance__label">Saldo semua dompet</span>
        <span class="fm-balance__amount" data-testid="balance"><CountUp value={home.total_balance} /></span>
        {#if changePct !== null}
          <span class="fm-balance__change" class:is-down={changePct < 0}>
            <Icon name={changePct >= 0 ? 'up' : 'down'} size="icon--sm" />
            {rp(home.net, { sign: true })} arus kas {monthLabel(month)}
          </span>
        {/if}
        {#if home.saved_this_month > 0}<span class="fm-balance__saved">Disisihkan ke tujuan bulan ini: {rp(home.saved_this_month)}</span>{/if}
      </div>
      <DompetArt class="fm-balance__art" />
      {#if spark}
        <svg class="fm-spark" viewBox="0 0 260 48" preserveAspectRatio="none" aria-hidden="true">
          <defs>
            <linearGradient id="fm-spark-fill" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#7fe3c8" stop-opacity=".5" />
              <stop offset="1" stop-color="#7fe3c8" stop-opacity=".02" />
            </linearGradient>
          </defs>
          <path class="fm-spark__area" d="{spark} L260,48 L0,48 Z" />
          <path class="fm-spark__line" d={spark} pathLength="1" />
        </svg>
      {/if}
    </section>

    {#if home.notices.length}
      <section class="stack-8" aria-label="Pengingat">
        {#each home.notices as n (n.key)}
          <button type="button" class="banner banner--warning notice-btn" onclick={() => go(n.path)}>
            <Icon name={noticeIcon(n.kind)} />
            <span class="banner__text"><span class="banner__title">{n.title}</span>{n.body}</span>
            <Icon name="chevron-right" />
          </button>
        {/each}
      </section>
    {/if}
    {#if dueRecurring > 0}
      <button type="button" class="banner banner--warning notice-btn" onclick={openRecurring} data-testid="recurring-due">
        <Icon name="repeat" />
        <span class="banner__text"><span class="banner__title">Ada {dueRecurring} transaksi berulang menunggu konfirmasi</span>Transaksi berulang tidak dicatat otomatis. Ketuk untuk memeriksa, lalu catat atau lewati satu per satu.</span>
        <Icon name="chevron-right" />
      </button>
    {/if}
    {#if negativeWallets.length}
      <Banner kind="warning" title="Ada dompet bersaldo negatif">
        {negativeWallets.map((a) => `${a.name} ${rp(a.balance)}`).join('; ')}. Biasanya karena pemasukan atau saldo awal belum dicatat — periksa di Lainnya → Dompet.
      </Banner>
    {/if}

    <!-- Arus kas bulan ini -->
    <section class="card fm-card rise" style="--d:180ms" aria-label="Arus kas {monthLabel(month)}">
      <div class="section">
        <h2 class="section__title">Arus kas</h2>
        <MonthNav label={monthLabel(month)} prevLabel="Bulan sebelumnya" nextLabel="Bulan berikutnya" onprev={() => (month = addMonths(month, -1))} onnext={() => (month = addMonths(month, 1))} />
      </div>
      <div class="fm-flow-nums">
        <div><span class="fm-flow-nums__label">Pemasukan</span><span class="fm-flow-nums__value money--income" data-testid="income">{rp(home.income)}</span></div>
        <div><span class="fm-flow-nums__label">Pengeluaran</span><span class="fm-flow-nums__value fm-expense" data-testid="expense">{rp(home.expense)}</span></div>
        <div><span class="fm-flow-nums__label">Selisih</span><span class="fm-flow-nums__value" class:money--income={home.net > 0} data-testid="net">{rp(home.net, { sign: true })}</span></div>
      </div>
      {#if daily.length > 1}
        <svg class="fm-mini" viewBox="0 0 320 84" preserveAspectRatio="none" role="img"
             aria-label="Grafik harian pemasukan dan pengeluaran {monthLabel(month)}">
          <defs>
            <linearGradient id="fm-fill-in" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#01796F" stop-opacity=".34" />
              <stop offset=".6" stop-color="#01796F" stop-opacity=".13" />
              <stop offset="1" stop-color="#01796F" stop-opacity=".015" />
            </linearGradient>
            <linearGradient id="fm-fill-out" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0" stop-color="#d92d20" stop-opacity=".3" />
              <stop offset=".6" stop-color="#d92d20" stop-opacity=".11" />
              <stop offset="1" stop-color="#d92d20" stop-opacity=".015" />
            </linearGradient>
          </defs>
          {#each [['income', 'fm-mini__in', 'fm-mini__area-in'], ['expense', 'fm-mini__out', 'fm-mini__area-out']] as [key, cls, areaCls] (key)}
            {@const max = Math.max(1, ...daily.flatMap((p) => [p.income, p.expense]))}
            {@const pts = daily.map((p, i) => `${((i / (daily.length - 1)) * 312 + 4).toFixed(1)},${(76 - (p[key] / max) * 64).toFixed(1)}`)}
            <path class={areaCls} d="M{pts.join(' L')} L316,80 L4,80 Z" />
            <path class={cls} pathLength="1" d="M{pts.join(' L')}" />
          {/each}
        </svg>
        <div class="between t-xs muted"><span><i class="sw sw--in"></i>Pemasukan</span><span><i class="sw sw--out"></i>Pengeluaran</span></div>
      {/if}
      <p class="hint">Selisih = pemasukan dikurangi pengeluaran. Setoran tabungan tidak dihitung pengeluaran.</p>
    </section>

    <!-- Wawasan lokal, bukan AI -->
    {#if topInsight}
      <button type="button" class="fm-insight rise" style="--d:240ms" onclick={() => go('/laporan')}>
        <span class="fm-insight__icon"><Icon name="sparkles" /></span>
        <span class="fm-insight__text">
          <span class="fm-insight__kicker">Wawasan untukmu</span>
          <span class="fm-insight__title">{topInsight.title}</span>
          <span class="fm-insight__body">{topInsight.body}</span>
        </span>
        <Icon name="chevron-right" />
      </button>
    {/if}

    <!-- Tagihan mendatang + kategori berdampingan -->
    <div class="fm-duo rise" style="--d:300ms">
      <section class="card fm-card" aria-label="Tagihan mendatang">
        <div class="section"><h2 class="section__title">Tagihan mendatang</h2><button type="button" class="btn btn--ghost" onclick={() => go('/rencana')}>Lihat semua</button></div>
        {#if upcoming.length}
          <ul class="fm-bills">
            {#each upcoming as b (b.id)}
              <li><span class="fm-bills__icon"><Icon name="calendar" size="icon--sm" /></span>
                <span class="fm-bills__text"><span class="fm-bills__name">{b.name}</span><span class="fm-bills__when">{b.when}</span></span>
                <span class="fm-bills__amount">{compact(b.amount)}</span></li>
            {/each}
          </ul>
        {:else}
          <p class="hint">Tidak ada tagihan belum lunas bulan ini. Bagus!</p>
        {/if}
      </section>
      <section class="card fm-card" aria-label="Pengeluaran per kategori">
        <div class="section"><h2 class="section__title">Pengeluaran per kategori</h2></div>
        {#if catItems.length}
          <Donut items={catItems} centerValue={compact(catItems.reduce((a, i) => a + i.amount, 0))} centerLabel="total"
                 label="Pengeluaran per kategori: {catItems.map((i) => `${i.name} ${rp(i.amount)}`).join(', ')}" />
        {:else}
          <p class="hint">Belum ada pengeluaran berkategori bulan ini.</p>
        {/if}
      </section>
    </div>

    <!-- Kuota 50/30/20 tetap mudah ditemukan -->
    <section class="card fm-card rise" style="--d:360ms" aria-label="Kuota anggaran">
      <div class="section"><h2 class="section__title">Kuota {app.settings.ratio_need}/{app.settings.ratio_want}/{app.settings.ratio_save} · {monthLabel(month)}</h2><button type="button" class="btn btn--ghost" onclick={() => go('/lainnya/pengaturan')}>Ubah rasio</button></div>
      {#if home.quotas}
        <div class="list fm-quota-list" data-testid="quotas"><Quota bucket="need" q={home.quotas.need} /><Quota bucket="want" q={home.quotas.want} /><Quota bucket="save" q={home.quotas.save} /></div>
        <p class="hint">
          Kuota dihitung dari pemasukan {monthLabel(month)} ({rp(home.quotas.income_base)}).
          Kebutuhan &amp; Keinginan berkurang oleh pengeluaran; <strong>Tabungan terisi oleh setoran tujuan</strong> di Rencana, yang mengurangi saldo dompet sumber.
          <button type="button" class="btn btn--ghost" onclick={() => learn('tabungan-tujuan')}>Pelajari</button>
        </p>
      {:else}
        <p>Belum ada pemasukan di {monthLabel(month)}. Catat pemasukan pertama agar kuota Kebutuhan, Keinginan, dan Tabungan bisa dihitung dari pendapatanmu.</p>
        <button type="button" class="btn" onclick={() => openSheet('catat', { initialKind: 'income' })}><Icon name="plus" size="icon--sm" />Catat pemasukan</button>
      {/if}
    </section>

    <div class="fm-cta rise" style="--d:420ms">
      <button type="button" class="btn btn--block fm-cta__plan" onclick={() => go('/rencana')}>Rencanakan bulan ini<Icon name="chevron-right" size="icon--sm" /></button>
      <button type="button" class="btn btn--secondary btn--block" data-testid="scan-struk" onclick={() => openSheet('scan')}><Icon name="camera" size="icon--sm" />Scan struk</button>
    </div>

    <section class="rise" style="--d:480ms">
      <div class="section"><h2 class="section__title">Akses cepat</h2></div>
      <div class="quick-list">
        {#each quick as q (q.title)}
          <button type="button" class="quick-row" onclick={q.onclick}>
            <span class="quick-row__icon"><Icon name={q.icon} /></span>
            <span class="quick-row__text"><span class="quick-row__title">{q.title}</span><span class="quick-row__sub">{q.sub}</span></span>
            <span class="quick-row__chev"><Icon name="chevron-right" /></span>
          </button>
        {/each}
      </div>
    </section>

    <section class="home-recent rise" style="--d:540ms">
      <div class="section"><h2 class="section__title">Transaksi terbaru</h2>{#if home.recent.length}<button type="button" class="btn btn--ghost" onclick={() => go('/riwayat')}>Lihat semua</button>{/if}</div>
      {#if home.recent.length}
        <div class="list">{#each home.recent as tx (tx.id)}<TxRow {tx} onclick={() => openSheet('aksi', { tx })} />{/each}</div>
      {:else}
        <div class="list"><Empty title="Belum ada transaksi" hint="Catat pengeluaran atau pemasukan pertamamu; ringkasan akan muncul di sini." action="Catat transaksi" onaction={() => openSheet('catat')} /></div>
      {/if}
    </section>
  {/if}
</main>

<style>
  .notice-btn { display: flex; align-items: center; gap: var(--space-12); width: 100%;
    min-height: var(--touch-comfort); text-align: left; font: inherit; cursor: pointer; }
  .notice-btn .banner__text { flex: 1; }
  .notice-btn:focus-visible { outline: 3px solid var(--color-accent); outline-offset: 2px; }
  .sw { display: inline-block; width: 14px; height: 4px; border-radius: 2px; margin-right: 6px; vertical-align: middle; }
  .sw--in { background: var(--color-save); } .sw--out { background: #5c6b66; }
  .fm-top__actions { display: inline-flex; align-items: center; gap: var(--space-8); }
  .fm-avatar { width: 40px; height: 40px; flex: none; padding: 0; border-radius: 50%; cursor: pointer;
    border: 2px solid var(--color-accent-soft); background: var(--color-accent-soft); color: var(--color-accent);
    display: grid; place-items: center; font: 700 var(--fs-base) / 1 var(--font-sans); overflow: hidden; }
  .fm-avatar img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .fm-avatar:focus-visible { outline: 3px solid var(--color-accent); outline-offset: 2px; }
</style>
