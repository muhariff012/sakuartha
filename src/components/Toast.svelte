<script>
  import { ui, dismissToast } from '../lib/ui.svelte.js';
  async function act() { const fn = ui.toast?.action?.fn; dismissToast(); await fn?.(); }
</script>

{#if ui.toast}
  {#key ui.toast.id}
  <div class="toast" class:toast--plain={!ui.toast?.action} class:toast--leaving={ui.toastLeaving} role="status">
    <span>{ui.toast?.text}</span>
    {#if ui.toast?.action}<button type="button" class="toast__action" onclick={act}>{ui.toast?.action?.label}</button>{/if}
  </div>
  {/key}
{/if}
