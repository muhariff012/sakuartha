<script>
  // Kalender tabungan: tanggal setoran + tenggat tujuan. Grid 7 kolom, sel >= 48px (target sentuh Android),
  // penanda tidak mengandalkan warna saja (titik + jumlah + label "Target" + aria-label lengkap).
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import { data } from '../lib/state.svelte.js';
  import { openSheet } from '../lib/ui.svelte.js';
  import { rp, todayISO, thisMonth, addMonths, monthLabel, daysInMonth, dateShort } from '../lib/format.js';

  let { goals = [] } = $props();
  let month = $state(thisMonth()), selected = $state(todayISO()), contribs = $state([]), error = $state('');
  let goalId = $state(null);
  const today = todayISO();
  $effect(() => { if (goalId === null && goals.length) goalId = goals[0].id; });
  $effect(() => {
    data.version; const m = month; let live = true;
    api.listContributionsMonth(m)
      .then((c) => { if (live) { contribs = c; error = ''; } })
      .catch((e) => { if (live) error = friendly(e); });
    return () => { live = false; };
  });

  const byDate = $derived.by(() => {
    const map = new Map();
    for (const c of contribs) {
      const list = map.get(c.contributed_on) ?? [];
      list.push(c); map.set(c.contributed_on, list);
    }
    return map;
  });
  const deadlines = $derived.by(() => {
    const map = new Map();
    for (const g of goals) {
      if (!g.target_date || g.target_date.slice(0, 7) !== month) continue;
      const list = map.get(g.target_date) ?? [];
      list.push(g); map.set(g.target_date, list);
    }
    return map;
  });
  // Senin sebagai hari pertama (kebiasaan Indonesia).
  const firstWeekday = $derived((new Date(Number(month.slice(0, 4)), Number(month.slice(5, 7)) - 1, 1).getDay() + 6) % 7);
  const cells = $derived.by(() => {
    const out = Array.from({ length: firstWeekday }, () => null);
    for (let d = 1; d <= daysInMonth(month); d++) out.push(`${month}-${String(d).padStart(2, '0')}`);
    return out;
  });
  const selectedContribs = $derived(byDate.get(selected) ?? []);
  const selectedDeadlines = $derived(deadlines.get(selected) ?? []);
  const selectedGoal = $derived(goals.find((g) => g.id === goalId) ?? null);
  const monthTotal = $derived(contribs.reduce((s, c) => s + c.amount, 0));

  function label(iso) {
    const list = byDate.get(iso) ?? [], due = deadlines.get(iso) ?? [];
    let text = dateShort(iso);
    if (iso === today) text += ', hari ini';
    if (list.length) text += `, ${list.length} setoran ${rp(list.reduce((s, c) => s + c.amount, 0))}`;
    if (due.length) text += `, tenggat ${due.map((g) => g.name).join(', ')}`;
    return text;
  }
  function move(n) { month = addMonths(month, n); }
</script>

<section class="card stack-8" aria-label="Kalender tabungan">
  <div class="cal-head">
    <div>
      <div class="section__title">Kalender tabungan</div>
      <p class="hint">Setoran {monthLabel(month)}: <strong>{rp(monthTotal)}</strong>. Ketuk tanggal untuk melihat atau menambah setoran.</p>
    </div>
    <div class="cal-nav">
      <button type="button" class="btn btn--icon" aria-label="Bulan sebelumnya" onclick={() => move(-1)}><Icon name="chevron-left" /></button>
      <span class="cal-month" aria-live="polite">{monthLabel(month)}</span>
      <button type="button" class="btn btn--icon" aria-label="Bulan berikutnya" onclick={() => move(1)}><Icon name="chevron-right" /></button>
    </div>
  </div>
  {#if month !== thisMonth()}
    <button type="button" class="btn btn--ghost" onclick={() => { month = thisMonth(); selected = today; }}>Kembali ke bulan ini</button>
  {/if}
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  <div class="cal-grid" role="grid" aria-label="Tanggal {monthLabel(month)}">
    {#each ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'] as d (d)}<span class="cal-dow" aria-hidden="true">{d}</span>{/each}
    {#each cells as iso, i (iso ?? `blank-${i}`)}
      {#if iso}
        {@const list = byDate.get(iso) ?? []}
        {@const due = deadlines.get(iso) ?? []}
        <button type="button" class="cal-day" class:is-today={iso === today} class:is-selected={iso === selected}
                aria-pressed={iso === selected} aria-label={label(iso)} onclick={() => (selected = iso)}>
          <span class="cal-num">{Number(iso.slice(8))}</span>
          {#if list.length}<span class="cal-mark"><span class="cal-dot" aria-hidden="true"></span>{list.length > 1 ? `${list.length}×` : ''}</span>{/if}
          {#if due.length}<span class="cal-due"><Icon name="target" size="icon--sm" />Target</span>{/if}
        </button>
      {:else}
        <span aria-hidden="true"></span>
      {/if}
    {/each}
  </div>
  <div class="cal-legend hint">
    <span><span class="cal-dot" aria-hidden="true"></span> ada setoran</span>
    <span><Icon name="target" size="icon--sm" /> tenggat tujuan</span>
    <span class="cal-today-key">lingkaran = hari ini</span>
  </div>

  <div class="stack-8" aria-live="polite">
    <div class="section__title">{dateShort(selected)}</div>
    {#if selectedDeadlines.length}
      <p class="hint"><Icon name="target" size="icon--sm" /> Tenggat: {selectedDeadlines.map((g) => `${g.name} (${rp(g.saved)} dari ${rp(g.target_amount)})`).join('; ')}</p>
    {/if}
    {#if selectedContribs.length}
      <div class="list">
        {#each selectedContribs as c (c.id)}
          <div class="setting row--static">
            <span class="setting__icon"><Icon name="piggy" /></span>
            <span class="setting__text">
              <span class="setting__title">{rp(c.amount)} · {c.goal_name}</span>
              <span class="setting__desc">{c.account_name ? `dari dompet ${c.account_name}` : 'setoran lama, tanpa dompet'}</span>
            </span>
          </div>
        {/each}
      </div>
    {:else}
      <p class="hint">Belum ada setoran pada tanggal ini.</p>
    {/if}
    {#if goals.length}
      <div class="cal-deposit">
        <div class="field">
          <label class="field__label" for="cal-goal">Setor ke tujuan</label>
          <div class="select"><select id="cal-goal" class="input" bind:value={goalId}>{#each goals as g (g.id)}<option value={g.id}>{g.name}</option>{/each}</select><Icon name="chevron-down" /></div>
        </div>
        <div class="field">
          <span class="field__label" aria-hidden="true">&nbsp;</span>
          <button type="button" class="btn btn--secondary btn--block" disabled={!selectedGoal}
                  onclick={() => openSheet('goal', { goal: selectedGoal, depositDate: selected })}>
            <Icon name="plus" size="icon--sm" />Setor pada {dateShort(selected)}
          </button>
        </div>
      </div>
    {:else}
      <button type="button" class="btn btn--secondary btn--block" onclick={() => openSheet('goal')}><Icon name="plus" size="icon--sm" />Tambah tujuan dulu</button>
    {/if}
  </div>
</section>

<style>
  .cal-head { display: flex; flex-wrap: wrap; gap: var(--space-8); align-items: start; justify-content: space-between; }
  .cal-nav { display: flex; align-items: center; gap: var(--space-8); }
  .cal-month { min-width: 8.5rem; text-align: center; font-weight: 600; }
  .cal-grid { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: var(--space-8); }
  .cal-dow { text-align: center; font-size: var(--fs-xs); color: var(--color-text-muted); font-weight: 600; padding-block: var(--space-4); }
  .cal-day {
    min-height: var(--touch-comfort); /* 48px target sentuh */
    display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2px;
    padding: var(--space-4); border: 1px solid var(--color-border); border-radius: var(--radius-md);
    background: var(--color-surface); color: var(--color-text); font: inherit; cursor: pointer;
  }
  .cal-day:hover { border-color: var(--color-border-input); }
  .cal-day:focus-visible { outline: 3px solid var(--color-accent); outline-offset: 2px; }
  .cal-day.is-today .cal-num { box-shadow: inset 0 0 0 2px var(--color-accent); border-radius: var(--radius-pill); }
  .cal-day.is-selected { background: var(--color-accent); border-color: var(--color-accent); color: var(--color-on-accent); }
  .cal-num { min-width: 1.75rem; padding-inline: var(--space-4); text-align: center; font-weight: 600; line-height: 1.5rem; }
  .cal-mark { display: inline-flex; align-items: center; gap: 2px; font-size: var(--fs-xs); color: var(--color-save); font-weight: 600; }
  .cal-day.is-selected .cal-mark, .cal-day.is-selected .cal-due { color: var(--color-on-accent); }
  .cal-dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; background: var(--color-save); vertical-align: middle; }
  .cal-day.is-selected .cal-dot { background: var(--color-on-accent); }
  .cal-due { display: inline-flex; align-items: center; gap: 2px; font-size: var(--fs-xs); color: var(--color-warning); font-weight: 600; }
  .cal-legend { display: flex; flex-wrap: wrap; gap: var(--space-16); }
  .cal-deposit { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--space-12); }
  .cal-deposit .btn { white-space: normal; }
  @media (max-width: 719px) { .cal-due { font-size: 0; } .cal-due :global(svg) { width: 14px; height: 14px; } }
  @media (min-width: 720px) {
    .cal-deposit { grid-template-columns: 1fr 1fr; }
    .cal-day { min-height: 64px; }
    .cal-num { font-size: var(--fs-lg); }
  }
  @media (prefers-reduced-motion: reduce) {
    .cal-day { transition: none; }
  }
</style>
