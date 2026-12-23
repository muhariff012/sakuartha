<script>
  import Tag from './Tag.svelte';
  import Icon from './Icon.svelte';
  import { BUCKETS } from '../lib/meta.js';
  import { rp } from '../lib/format.js';
  let { bucket, q } = $props();

  const status = $derived.by(() => {
    if (bucket === 'save') return q.achieved ? { cls: 'ok', icon: 'ok', text: 'Tercapai' } : { cls: 'neutral', icon: 'info', text: 'Belum tercapai' };
    if (q.state === 'over') return { cls: 'over', icon: 'alert', text: 'Melebihi kuota' };
    if (q.state === 'warn') return { cls: 'warn', icon: 'warn', text: 'Hampir habis' };
    return { cls: 'ok', icon: 'ok', text: 'Aman' };
  });
  const left = $derived(bucket === 'save'
    ? q.used > q.limit ? `Lebih ${rp(q.used - q.limit)}` : q.used === q.limit ? 'Pas' : `Kurang ${rp(q.limit - q.used)}`
    : q.left >= 0 ? `Sisa ${rp(q.left)}` : `Lebih ${rp(-q.left)}`);
  const amounts = $derived(bucket === 'save' ? `${rp(q.used)} disisihkan, target ${rp(q.limit)}` : `${rp(q.used)} dari ${rp(q.limit)}`);
</script>

<div class="quota quota--{bucket} quota--{status.cls}" data-bucket={bucket}>
  <div class="quota__head"><Tag kind={bucket} /><span class="quota__left">{left}</span></div>
  <div class="progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow={Math.min(q.pct, 100)} aria-label="{BUCKETS[bucket].label} {q.pct} persen"><div class="progress__bar" style:--pct={q.pct}></div></div>
  <div class="quota__meta"><span>{amounts}</span><span class="quota__status"><Icon name={status.icon} size="icon--sm" />{status.text}</span></div>
</div>
