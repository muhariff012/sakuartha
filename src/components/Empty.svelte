<script>
  import Icon from './Icon.svelte';
  let { title, hint = '', action = '', onaction } = $props();
</script>

<div class="empty">
  <svg class="empty__art" aria-hidden="true" focusable="false"><use href="#art-empty" /></svg>
  <h3 class="empty__title">{title}</h3>
  {#if hint}<p class="empty__hint">{hint}</p>{/if}
  {#if action}<button type="button" class="btn" onclick={onaction}><Icon name="plus" size="icon--sm" />{action}</button>{/if}
</div>
