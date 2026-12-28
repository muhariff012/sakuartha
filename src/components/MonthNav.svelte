<script>
  import Icon from './Icon.svelte';
  let { label, prevLabel = 'Sebelumnya', nextLabel = 'Berikutnya', onprev, onnext } = $props();
</script>

<div class="month-nav">
  <button type="button" class="btn btn--icon" aria-label={prevLabel} onclick={onprev}><Icon name="chevron-left" /></button>
  <span class="month-nav__label" aria-live="polite">{label}</span>
  <button type="button" class="btn btn--icon" aria-label={nextLabel} onclick={onnext}><Icon name="chevron-right" /></button>
</div>
