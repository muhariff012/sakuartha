<script>
  import { onMount } from 'svelte';
  import { compact } from '../lib/format.js';
  /** Batang pemasukan (hijau) vs pengeluaran (biru) per titik series.
      Merah tidak dipakai di sini agar identitas biru-hijau terjaga;
      legenda + label nilai menjaga arti tanpa bergantung warna saja. */
  let { series, label = '', expenseOnly = false } = $props();
  const max = $derived(Math.max(1, ...series.flatMap((p) => expenseOnly ? [p.expense] : [p.income, p.expense])));
  let shown = $state(false);
  onMount(() => { const id = requestAnimationFrame(() => (shown = true)); return () => cancelAnimationFrame(id); });
</script>

<div class="bars" role="img" aria-label={label}>
  {#each series as p, i (p.key ?? p.label)}
    <div class="bars__group">
      <div class="bars__pair">
        {#if !expenseOnly}<span class="bars__bar bars__bar--in" style="height:{shown ? Math.max((p.income / max) * 100, p.income ? 3 : 0) : 0}%; transition-delay:{i * 60}ms" title="{p.label}: masuk {compact(p.income)}"></span>{/if}
        <span class="bars__bar bars__bar--out" style="height:{shown ? Math.max((p.expense / max) * 100, p.expense ? 3 : 0) : 0}%; transition-delay:{i * 60 + 40}ms" title="{p.label}: keluar {compact(p.expense)}"></span>
      </div>
      <span class="bars__label">{p.label}</span>
    </div>
  {/each}
</div>
<div class="between t-xs muted chart-legend">
  {#if !expenseOnly}<span><i class="sw sw--in"></i>Pemasukan (hijau)</span>{/if}
  <span><i class="sw sw--out"></i>Pengeluaran{expenseOnly ? "" : " (merah)"}</span>
</div>

<style>
  .bars { display: flex; align-items: stretch; gap: 6px; height: 150px; padding-top: 8px; }
  .bars__group { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .bars__pair { flex: 1; display: flex; align-items: flex-end; justify-content: center; gap: 3px;
    border-bottom: 1px solid var(--color-border); }
  .bars__bar { width: min(16px, 42%); border-radius: 5px 5px 0 0; min-height: 0;
    transition: height 650ms cubic-bezier(.22,1,.36,1); }
  .bars__bar--in { background: linear-gradient(180deg, #02a08d, var(--color-save)); }
  .bars__bar--out { background: linear-gradient(180deg, #93a69e, #4f7d6b); }
  .bars__label { text-align: center; font-size: 10.5px; color: var(--color-text-muted);
    padding-top: 5px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .chart-legend { margin-top: 6px; }
  .sw { display: inline-block; width: 10px; height: 10px; border-radius: 3px; margin-right: 6px; vertical-align: -1px; }
  .sw--in { background: var(--color-save); } .sw--out { background: #4f7d6b; }
  @media (prefers-reduced-motion: reduce) { .bars__bar { transition: none; } }
</style>
