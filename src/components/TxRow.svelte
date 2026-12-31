<script>
  import Icon from './Icon.svelte';
  import Tag from './Tag.svelte';
  import { sourceLabel } from '../lib/meta.js';
  import { signed, timeLabel } from '../lib/format.js';
  let { tx, onclick } = $props();
  const kind = $derived(tx.kind === 'income' ? 'in' : tx.bucket);
  const icon = $derived(tx.kind === 'income' ? 'income' : tx.bucket === 'need' ? 'basket' : 'sparkles');
</script>

<button type="button" class="row" {onclick} data-id={tx.id}>
  <span class="row__icon row__icon--{kind}"><Icon name={icon} size="icon--sm" /></span>
  <span class="row__text">
    <span class="row__title">{tx.name}</span>
    <span class="row__sub">
      {#if tx.kind === 'income'}<Tag kind="pos" label={sourceLabel(tx.source)} icon="income" />{:else}<Tag kind={tx.bucket} />{/if}
      <span>{timeLabel(tx.created_at)} · {tx.account_name}{#if tx.category_name} · {tx.category_name}{/if}</span>
      {#if tx.has_photo}<span class="row__photo" role="img" aria-label="Ada foto lampiran" title="Ada foto lampiran"><Icon name="image" size="icon--sm" /></span>{/if}
    </span>
  </span>
  <span class="row__amount {tx.kind === 'income' ? 'money--income' : 'money--expense'}">{signed(tx.kind, tx.amount)}</span>
</button>

<style>
  .row__photo { display: inline-flex; flex: none; color: var(--color-text-muted); }
</style>
