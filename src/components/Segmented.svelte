<script>
  let { options, value = $bindable(), label = '', onchange } = $props();
  const activeIndex = $derived(Math.max(0, options.findIndex((o) => o.value === value)));
</script>

<!-- Indikator aktif bergeser (transform) di belakang tombol; tombol tetap sumber aria-pressed. -->
<div class="segmented" role="group" aria-label={label} style:--seg-n={options.length} style:--seg-i={activeIndex}>
  <span class="segmented__indicator" aria-hidden="true"></span>
  {#each options as o (o.value)}
    <button type="button" aria-pressed={value === o.value} onclick={() => { value = o.value; onchange?.(o.value); }}>{o.label}</button>
  {/each}
</div>
