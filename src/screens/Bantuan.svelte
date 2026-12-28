<script>
  // Bantuan konsep di dalam aplikasi, dibuka dari Lainnya (dan dirujuk Beranda/Rencana).
  import Icon from '../components/Icon.svelte';
  import { HELP_TOPICS, BUCKETS } from '../lib/meta.js';
  import { help } from '../lib/state.svelte.js';

  let openId = $state(help.topic || HELP_TOPICS[0].id);
  $effect(() => { if (help.topic) openId = help.topic; });
</script>

<header class="app-bar app-bar--back">
  <button type="button" class="btn btn--icon" aria-label="Kembali ke Lainnya" onclick={() => { help.open = false; help.topic = ''; }}><Icon name="chevron-left" /></button>
  <h1 class="app-bar__title">Bantuan &amp; konsep</h1>
</header>
<main class="screen stack">
  <p class="hint">Penjelasan singkat cara SakuArtha membagi uangmu. Semua bekerja tanpa internet; data hanya ada di perangkat ini.</p>
  <div class="list" aria-label="Tiga kelompok anggaran">
    {#each Object.entries(BUCKETS) as [key, b] (key)}
      <div class="setting row--static">
        <span class="setting__icon"><Icon name={b.icon} /></span>
        <span class="setting__text">
          <span class="setting__title">{b.label}</span>
          <span class="setting__desc">{b.desc} Contoh: {b.examples}</span>
        </span>
      </div>
    {/each}
  </div>
  {#each HELP_TOPICS as t (t.id)}
    <section class="card stack-8">
      <button type="button" class="help-head" aria-expanded={openId === t.id}
              onclick={() => (openId = openId === t.id ? '' : t.id)}>
        <span class="setting__icon"><Icon name={t.icon} /></span>
        <span class="help-title">{t.title}</span>
        <Icon name={openId === t.id ? 'chevron-down' : 'chevron-right'} />
      </button>
      {#if openId === t.id}
        {#each t.body as para (para)}<p>{para}</p>{/each}
      {/if}
    </section>
  {/each}
</main>

<style>
  .help-head {
    display: flex; align-items: center; gap: var(--space-12); width: 100%;
    min-height: var(--touch-comfort); padding: 0; border: 0; background: none;
    color: var(--color-text); font: inherit; text-align: left; cursor: pointer;
  }
  .help-head:focus-visible { outline: 3px solid var(--color-accent); outline-offset: 2px; border-radius: var(--radius-md); }
  .help-title { flex: 1; font-weight: 600; font-size: var(--fs-lg); line-height: var(--lh-lg); }
</style>
