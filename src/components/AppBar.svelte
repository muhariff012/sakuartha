<script>
  import Icon from './Icon.svelte';
  import { replace } from '../lib/router.svelte.js';
  let { title, back = null, actions = [] } = $props();
</script>

<header class="app-bar" class:app-bar--back={back}>
  {#if back}<button type="button" class="btn btn--icon" aria-label="Kembali" onclick={() => replace(back)}><Icon name="chevron-left" /></button>{/if}
  <h1 class="app-bar__title">{title}</h1>
  {#each actions as a (a.label)}<button type="button" class="btn btn--icon app-bar__action" aria-label={a.label} onclick={a.onclick}><Icon name={a.icon} /><span>{a.label}</span></button>{/each}
</header>
