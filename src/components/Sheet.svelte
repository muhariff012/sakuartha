<script>
  import Icon from './Icon.svelte';
  import { ui, closeSheet } from '../lib/ui.svelte.js';
  let { title, children, footer } = $props();
  let dlg;
  // <dialog> asli: fokus terkunci di dalamnya; Esc / Kembali menutupnya.
  $effect(() => { dlg.showModal(); return () => { if (dlg?.open) dlg.close(); }; });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
<dialog class="sheet" class:sheet--leaving={ui.sheetLeaving} bind:this={dlg} aria-labelledby="sheet-title" oncancel={(e) => { e.preventDefault(); closeSheet(); }} onclick={(e) => { if (e.target === dlg) closeSheet(); }}>
  <div class="sheet__header">
    <h2 class="sheet__title" id="sheet-title">{title}</h2>
    <button type="button" class="btn btn--icon" aria-label="Tutup" onclick={closeSheet}><Icon name="x" /></button>
  </div>
  <div class="sheet__body">{@render children?.()}</div>
  {#if footer}<div class="sheet__footer">{@render footer()}</div>{/if}
</dialog>
