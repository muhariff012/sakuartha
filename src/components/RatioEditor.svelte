<script>
  import Tag from './Tag.svelte';
  import Icon from './Icon.svelte';
  import { digitsOf } from '../lib/format.js';
  import { BUCKETS } from '../lib/meta.js';
  /** ratio: { need, want, save } (objek $state milik pemanggil). Total harus 100. */
  let { ratio = $bindable() } = $props();
  const keys = ['need', 'want', 'save'];
  const total = $derived(ratio.need + ratio.want + ratio.save);
  const note = $derived(total === 100 ? '(pas)' : total > 100 ? `(kelebihan ${total - 100}%)` : `(kurang ${100 - total}%)`);
  function typed(k, e) { ratio[k] = Math.min(100, Number(digitsOf(e.currentTarget.value).slice(0, 3) || 0)); }
</script>

<div class="list">
  {#each keys as k (k)}
    <div class="ratio ratio--{k}">
      <div class="ratio__head">
        <Tag kind={k} />
        <span class="ratio__pct"><input class="input input--num" inputmode="numeric" value={ratio[k]} oninput={(e) => typed(k, e)} aria-label="Persen {BUCKETS[k].label}" /><span>%</span></span>
      </div>
      <input class="range" type="range" min="0" max="100" step="1" bind:value={ratio[k]} style:--pct={ratio[k]} aria-label="Slider {BUCKETS[k].label}" />
    </div>
  {/each}
  <div class="total" class:total--ok={total === 100} class:total--bad={total !== 100}>
    <span>Total</span>
    <span class="total__state"><Icon name={total === 100 ? 'ok' : 'alert'} size="icon--sm" />{total}% {note}</span>
  </div>
</div>
