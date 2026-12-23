<script>
  import { compact } from '../lib/format.js';
  /** Diagram garis pemasukan vs pengeluaran. series: [{label, income, expense}] urut waktu. */
  let { series, label } = $props();
  const X0 = 46, X1 = 304, BASE = 132, HEIGHT = 102;
  function niceMax(v) { const p = 10 ** Math.floor(Math.log10(v)); const n = v / p; return (n <= 1 ? 1 : n <= 2 ? 2 : n <= 5 ? 5 : 10) * p; }
  const max = $derived(niceMax(Math.max(1, ...series.flatMap((p) => [p.income, p.expense]))));
  const x = (i) => series.length <= 1 ? (X0 + X1) / 2 : X0 + (i * (X1 - X0)) / (series.length - 1);
  const y = (v) => BASE - (v * HEIGHT) / max;
  // Garis melengkung halus (Catmull-Rom -> Bezier) seperti referensi, titik data tetap sama.
  const line = (key) => {
    const pts = series.map((p, i) => [x(i), y(p[key])]);
    if (pts.length < 3) return pts.map(([px, py], i) => `${i ? 'L' : 'M'}${px.toFixed(1)},${py.toFixed(1)}`).join(' ');
    let d = `M${pts[0][0].toFixed(1)},${pts[0][1].toFixed(1)}`;
    for (let i = 0; i < pts.length - 1; i++) {
      const p0 = pts[Math.max(0, i - 1)], p1 = pts[i], p2 = pts[i + 1], p3 = pts[Math.min(pts.length - 1, i + 2)];
      const c1x = p1[0] + (p2[0] - p0[0]) / 6, c1y = p1[1] + (p2[1] - p0[1]) / 6;
      const c2x = p2[0] - (p3[0] - p1[0]) / 6, c2y = p2[1] - (p3[1] - p1[1]) / 6;
      d += ` C${c1x.toFixed(1)},${c1y.toFixed(1)} ${c2x.toFixed(1)},${c2y.toFixed(1)} ${p2[0].toFixed(1)},${p2[1].toFixed(1)}`;
    }
    return d;
  };
  const area = (key) => series.length > 1 ? `${line(key)} L${x(series.length - 1)},${BASE} L${x(0)},${BASE} Z` : '';
  const step = $derived(Math.max(1, Math.ceil(series.length / 7)));
</script>

<svg class="linechart" viewBox="0 0 320 172" role="img" aria-label={label}>
  <defs>
    <linearGradient id="lc-fill-inc" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#01796F" stop-opacity=".34" />
      <stop offset=".55" stop-color="#01796F" stop-opacity=".14" />
      <stop offset="1" stop-color="#01796F" stop-opacity=".015" />
    </linearGradient>
    <linearGradient id="lc-fill-exp" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#d92d20" stop-opacity=".3" />
      <stop offset=".55" stop-color="#d92d20" stop-opacity=".12" />
      <stop offset="1" stop-color="#d92d20" stop-opacity=".015" />
    </linearGradient>
  </defs>
  {#each [0, 0.5, 1] as t (t)}
    <line class="grid" x1={X0} x2={X1} y1={BASE - t * HEIGHT} y2={BASE - t * HEIGHT} />
    <text x="40" y={BASE - t * HEIGHT + 4} text-anchor="end">{t === 0 ? '0' : compact(max * t)}</text>
  {/each}
  <path class="area-inc" d={area('income')} />
  <path class="area-exp" d={area('expense')} />
  <path class="line-inc" pathLength="1" d={line('income')} />
  <path class="line-exp" pathLength="1" d={line('expense')} />
  {#each series as p, i (p.label + i)}
    <circle class="dot-inc" cx={x(i)} cy={y(p.income)} r="3.4"><title>{p.label}: masuk {compact(p.income)}</title></circle>
    <circle class="dot-exp" cx={x(i)} cy={y(p.expense)} r="3.4"><title>{p.label}: keluar {compact(p.expense)}</title></circle>
    {#if i % step === 0 || i === series.length - 1}<text x={x(i)} y="154" text-anchor={i === 0 ? 'start' : i === series.length - 1 ? 'end' : 'middle'}>{p.label}</text>{/if}
  {/each}
</svg>
<div class="between t-xs muted chart-legend">
  <span><i class="sw sw--inc"></i>Pemasukan (hijau)</span>
  <span><i class="sw sw--exp"></i>Pengeluaran (merah)</span>
</div>

<style>
  .linechart { width: 100%; height: auto; display: block; }
  .linechart text { font-size: 10px; fill: var(--color-text-muted); }
  .linechart .grid { stroke: var(--color-border); stroke-width: 1; }
  .line-inc, .line-exp { fill: none; stroke-width: 2.6; stroke-linecap: round; stroke-linejoin: round;
    stroke-dasharray: 1; stroke-dashoffset: 1; animation: lc-draw 1100ms ease-out 150ms forwards; }
  .line-inc { stroke: #01796F; }
  .line-exp { stroke: var(--color-expense); animation-delay: 300ms; }
  /* Area fill gradasi transparan di bawah garis, muncul halus bersama garisnya. */
  .area-inc, .area-exp { transform-box: fill-box; transform-origin: 50% 100%;
    animation: lc-fill 1100ms ease-out 150ms both; }
  .area-inc { fill: url(#lc-fill-inc); }
  .area-exp { fill: url(#lc-fill-exp); animation-delay: 300ms; }
  @keyframes lc-draw { to { stroke-dashoffset: 0; } }
  @keyframes lc-fill { from { opacity: 0; transform: scaleY(.55); } to { opacity: 1; transform: scaleY(1); } }
  @media (prefers-reduced-motion: reduce) {
    .line-inc, .line-exp, .area-inc, .area-exp { animation: none; }
    .line-inc, .line-exp { stroke-dashoffset: 0; }
  }
  .dot-inc { fill: #01796F; stroke: var(--color-surface); stroke-width: 1.4; }
  .dot-exp { fill: var(--color-expense); stroke: var(--color-surface); stroke-width: 1.4; }
  .chart-legend { margin-top: 2px; }
  .sw { display: inline-block; width: 14px; height: 4px; border-radius: 2px; margin-right: 6px; vertical-align: middle; }
  .sw--inc { background: #01796F; } .sw--exp { background: var(--color-expense); }
</style>
