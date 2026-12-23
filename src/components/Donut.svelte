<script>
  import { onMount } from 'svelte';
  import { compact } from '../lib/format.js';
  /** Donut kategori: items [{name, amount, color}]. Legenda nama+persen selalu tampil
      (tidak hanya mengandalkan warna). Segmen menggambar masuk saat tampil. */
  let { items, centerLabel = '', centerValue = '', label = '' } = $props();
  const total = $derived(items.reduce((a, i) => a + i.amount, 0));
  const R = 34, C = 2 * Math.PI * R;
  let shown = $state(false);
  onMount(() => { const id = requestAnimationFrame(() => (shown = true)); return () => cancelAnimationFrame(id); });
  const segs = $derived.by(() => {
    let acc = 0;
    return items.map((i) => {
      const frac = total > 0 ? i.amount / total : 0;
      const s = { ...i, frac, pct: Math.round(frac * 100), dash: frac * C, offset: -acc * C };
      acc += frac; return s;
    });
  });
</script>

<div class="donut-wrap">
  <svg class="donut" viewBox="0 0 88 88" role="img" aria-label={label}>
    <circle class="donut__track" cx="44" cy="44" r={R} />
    {#each segs as s, i (s.name)}
      <circle class="donut__seg" cx="44" cy="44" r={R} stroke={s.color}
        stroke-dasharray="{shown ? Math.max(s.dash - 2, 0) : 0} {C}"
        stroke-dashoffset={s.offset} style="transition-delay:{i * 90}ms">
        <title>{s.name}: {compact(s.amount)} ({s.pct}%)</title>
      </circle>
    {/each}
    {#if centerValue}<text class="donut__value" x="44" y="43" text-anchor="middle">{centerValue}</text>{/if}
    {#if centerLabel}<text class="donut__label" x="44" y="56" text-anchor="middle">{centerLabel}</text>{/if}
  </svg>
  <ul class="donut-legend">
    {#each segs as s (s.name)}
      <li><i style="background:{s.color}"></i><span class="donut-legend__name">{s.name}</span><span class="donut-legend__pct">{s.pct}%</span></li>
    {/each}
  </ul>
</div>

<style>
  .donut-wrap { display: flex; align-items: center; gap: 14px; min-width: 0; }
  .donut { width: 96px; height: 96px; flex: none; transform: rotate(-90deg); }
  .donut__track { fill: none; stroke: var(--color-surface-2); stroke-width: 13; }
  .donut__seg { fill: none; stroke-width: 13; stroke-linecap: butt;
    transition: stroke-dasharray 700ms cubic-bezier(.22,1,.36,1); }
  .donut__value { font-size: 13px; font-weight: 800; fill: var(--color-text); transform: rotate(90deg); transform-origin: 44px 44px; }
  .donut__label { font-size: 8.5px; fill: var(--color-text-muted); transform: rotate(90deg); transform-origin: 44px 44px; }
  .donut-legend { list-style: none; margin: 0; padding: 0; display: grid; gap: 5px; min-width: 0; flex: 1; }
  .donut-legend li { display: flex; align-items: center; gap: 7px; font-size: 12.5px; min-width: 0; }
  .donut-legend i { width: 9px; height: 9px; border-radius: 3px; flex: none; }
  .donut-legend__name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--color-text-muted); }
  .donut-legend__pct { font-weight: 700; font-variant-numeric: tabular-nums; }
  @media (prefers-reduced-motion: reduce) { .donut__seg { transition: none; } }
</style>
