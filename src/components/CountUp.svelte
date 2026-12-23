<script>
  import { rp } from '../lib/format.js';
  /** Angka rupiah naik halus ke nilai akhir; langsung tampil bila reduced-motion. */
  let { value = 0, sign = false, plain = false } = $props();
  let shown = $state(0);
  $effect(() => {
    const target = value;
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) { shown = target; return; }
    let raf, start;
    const from = 0;
    const step = (t) => {
      start ??= t;
      const p = Math.min((t - start) / 800, 1);
      const eased = 1 - (1 - p) ** 3;
      shown = Math.round(from + (target - from) * eased);
      if (p < 1) raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  });
</script>
<span aria-label={plain ? String(value) : rp(value, { sign })}>{plain ? shown : rp(shown, { sign })}</span>
