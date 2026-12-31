<script>
  import { ui, closeConfirm } from '../lib/ui.svelte.js';
  let dlg = $state();
  $effect(() => {
    if (ui.confirm && dlg && !dlg.open) dlg.showModal();
    if (!ui.confirm && dlg?.open) dlg.close();
  });
  async function accept() { const fn = ui.confirm?.onconfirm; closeConfirm(); await fn?.(); }
</script>

{#if ui.confirm}
  <dialog class="dialog" class:dialog--leaving={ui.confirmLeaving} bind:this={dlg} aria-labelledby="cf-title" oncancel={(e) => { e.preventDefault(); closeConfirm(); }}>
    <h2 class="dialog__title" id="cf-title">{ui.confirm?.title}</h2>
    {#if ui.confirm?.text}<p class="muted">{ui.confirm?.text}</p>{/if}
    <div class="dialog__actions">
      <button type="button" class="btn btn--secondary" onclick={closeConfirm}>Batal</button>
      <button type="button" class="btn {ui.confirm?.danger ? 'btn--danger' : ''}" onclick={accept}>{ui.confirm?.confirmLabel ?? 'Ya'}</button>
    </div>
  </dialog>
{/if}
