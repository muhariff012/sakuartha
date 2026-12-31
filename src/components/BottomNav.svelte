<script>
  import Icon from './Icon.svelte';
  import logo from '../assets/logo.svg';
  import { goTab } from '../lib/router.svelte.js';
  import { openSheet } from '../lib/ui.svelte.js';
  import { app } from '../lib/state.svelte.js';
  import { t } from '../lib/i18n.js';
  const L = $derived(t(app.settings?.locale));
  let { active } = $props();
  // Tepat 5 slot di mobile: Beranda, Wawasan, tombol + Catat di tengah,
  // Rencana, Lainnya. Riwayat ada di Lainnya dan akses cepat Beranda.
  const items = $derived([
    { key: 'beranda', path: '/beranda', icon: 'home', label: L.navHome },
    { key: 'laporan', path: '/laporan', icon: 'chart', label: L.navInsights },
    { key: 'rencana', path: '/rencana', icon: 'target', label: L.navPlan },
    { key: 'lainnya', path: '/lainnya', icon: 'grid', label: L.navMore },
  ]);
  const rawIndex = $derived(Math.max(0, items.findIndex((it) => it.key === active)));
  // Di mobile ada tombol + di tengah (slot ke-3), indikator bergeser melewatinya.
  const activeIndex = $derived(rawIndex >= 2 ? rawIndex + 1 : rawIndex);
</script>

<!-- Satu navigasi, dua rupa (responsive.css): <900px bilah bawah berikon+label,
     >=900px sidebar kiri berlabel dengan merek, tombol Catat, dan petunjuk shortcut.
     Indikator aktif adalah satu elemen yang bergeser (transform) mengikuti tab. -->
<nav class="bottom-nav" aria-label={L.navMain}>
  <div class="nav-brand"><img src={logo} alt="" width="32" height="32" /><span>SakuArtha</span></div>
  <button type="button" class="btn nav-catat" onclick={() => openSheet('catat')}><Icon name="plus" size="icon--sm" />{L.navRecord}<kbd>Ctrl K</kbd></button>
  <div class="nav-items" style:--nav-i={activeIndex} style:--nav-i-d={rawIndex}>
    <span class="nav-indicator" aria-hidden="true"></span>
    {#each items as it, i (it.key)}
      {#if i === 2}<button type="button" class="nav-plus" aria-label={L.navRecordTx} onclick={() => openSheet('catat')}><Icon name="plus" /></button>{/if}
      <a class="nav-item" href={'#' + it.path} aria-current={active === it.key ? 'page' : undefined}
         aria-keyshortcuts="Alt+{i + 1}" title="{it.label} (Alt+{i + 1})"
         onclick={(e) => { e.preventDefault(); goTab(it.path); }}>
        <span class="nav-item__icon"><Icon name={it.icon} /></span><span class="nav-item__label">{it.label}</span>
      </a>
    {/each}
  </div>
  <p class="nav-hint">{L.navHint}</p>
</nav>
