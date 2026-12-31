<script>
  import './styles/responsive.css'; // lapisan desktop/mobile + animasi
  import './styles/redesign.css'; // redesain v0.1.1 ala referensi user
  import './styles/flowmint.css'; // pembaruan gaya FlowMint biru-hijau
  import './styles/professional.css';
  import './styles/simple.css'; // sederhana & jelas ala referensi, elemen original; paling akhir
  import { onMount } from 'svelte';
  import { friendly } from './lib/api.js';
  import { app, load } from './lib/state.svelte.js';
  import { router, goTab } from './lib/router.svelte.js';
  import { ui, openSheet, closeSheet, initPlatform } from './lib/ui.svelte.js';
  import BottomNav from './components/BottomNav.svelte';
  import Banner from './components/Banner.svelte';
  import Icon from './components/Icon.svelte';
  import Toast from './components/Toast.svelte';
  import ConfirmDialog from './components/ConfirmDialog.svelte';
  import SheetHost from './components/SheetHost.svelte';
  import Beranda from './screens/Beranda.svelte';
  import Riwayat from './screens/Riwayat.svelte';
  import Laporan from './screens/Laporan.svelte';
  import Rencana from './screens/Rencana.svelte';
  import Lainnya from './screens/Lainnya.svelte';
  import Dompet from './screens/Dompet.svelte';
  import Kalkulator from './screens/Kalkulator.svelte';
  import Profil from './screens/Profil.svelte';
  import Pengaturan from './screens/Pengaturan.svelte';
  import Cadangan from './screens/Cadangan.svelte';
  import Onboarding from './screens/Onboarding.svelte';
  import Kunci from './screens/Kunci.svelte';

  const routes = {
    '/beranda': { c: Beranda, tab: 'beranda', fab: true }, '/riwayat': { c: Riwayat, tab: 'lainnya', fab: true },
    '/laporan': { c: Laporan, tab: 'laporan' }, '/rencana': { c: Rencana, tab: 'rencana', fab: true }, '/lainnya': { c: Lainnya, tab: 'lainnya' },
    '/lainnya/dompet': { c: Dompet }, '/lainnya/kalkulator': { c: Kalkulator }, '/lainnya/profil': { c: Profil },
    '/lainnya/pengaturan': { c: Pengaturan }, '/lainnya/cadangan': { c: Cadangan },
  };
  const TAB_PATHS = ['/beranda', '/laporan', '/rencana', '/lainnya'];
  let fatal = $state('');
  const route = $derived(routes[router.path] ?? routes['/beranda']);
  const Screen = $derived(route.c);
  const main = $derived(app.ready && !app.locked && app.settings?.onboarding_done);
  // Sub-layar di bawah Lainnya tetap menyorot tab Lainnya di sidebar desktop.
  const activeTab = $derived(route.tab ?? 'lainnya');

  onMount(() => {
    initPlatform();
    load().catch((e) => { fatal = friendly(e); });
    // Kunci ulang bila aplikasi di latar belakang lebih dari 30 detik.
    let hiddenAt = 0;
    const onVis = () => {
      if (document.hidden) hiddenAt = Date.now();
      else if (app.lock.enabled && hiddenAt && Date.now() - hiddenAt > 30_000) { closeSheet(true); app.locked = true; }
    };
    document.addEventListener('visibilitychange', onVis);
    // Shortcut desktop: Ctrl/Cmd+K mencatat, Alt+1..4 pindah tab. Mati saat terkunci,
    // onboarding, atau ada lembar/konfirmasi terbuka (fokus sedang terkunci di dialog).
    const onKey = (e) => {
      if (!main || ui.sheet || ui.confirm || e.repeat) return;
      if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === 'k') { e.preventDefault(); openSheet('catat'); }
      else if (e.altKey && !e.ctrlKey && !e.metaKey && e.key >= '1' && e.key <= '4') { e.preventDefault(); goTab(TAB_PATHS[Number(e.key) - 1]); }
    };
    window.addEventListener('keydown', onKey);
    return () => { document.removeEventListener('visibilitychange', onVis); window.removeEventListener('keydown', onKey); };
  });
</script>

<div class="app" data-shell={main ? 'main' : 'plain'} data-dir={router.dir} data-tab={main ? activeTab : undefined}
     data-nav={main && route.tab ? '' : undefined} data-fab={main && route.fab ? '' : undefined}>
  {#if fatal}
    <main class="screen screen--center"><Banner kind="danger" title="Data tidak bisa dibuka" role="alert">{fatal}</Banner></main>
  {:else if !app.ready}
    <main class="screen" aria-busy="true"></main>
  {:else if app.locked}
    <Kunci />
  {:else if !app.settings.onboarding_done}
    <Onboarding />
  {:else}
    <!-- Navigasi sebelum isi di DOM agar urutan Tab keyboard sama dengan urutan visual
         (sidebar kiri di desktop); di mobile CSS mengurutkannya ke bawah. Di sub-layar
         navigasi disembunyikan di mobile (ada tombol Kembali), tampil sebagai sidebar di desktop. -->
    <BottomNav active={activeTab} />
    {#key router.path}<Screen />{/key}
    {#if route.fab}<button type="button" class="fab" onclick={() => openSheet('catat')} data-testid="fab"><Icon name="plus" /><span>Catat</span></button>{/if}
    <Toast />
    {#if ui.sheet}{#key ui.sheet?.id}<SheetHost sheet={ui.sheet} />{/key}{/if}
  {/if}
</div>
<ConfirmDialog />
