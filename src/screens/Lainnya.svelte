<script>
  import AppBar from '../components/AppBar.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import Bantuan from './Bantuan.svelte';
  import { app, help, openHelp } from '../lib/state.svelte.js';
  import { rp, daysSince, dateShort } from '../lib/format.js';

  const last = $derived(app.settings.last_backup_at);
  const old = $derived(last === null || daysSince(last) >= app.settings.notify_backup_days);
  const total = $derived(app.accounts.reduce((s, a) => s + a.balance, 0));
  const items = $derived([
    { path: '/riwayat', icon: 'list', title: 'Riwayat', desc: 'Semua transaksi, cari dan saring' },
    { path: '/lainnya/dompet', icon: 'wallet', title: 'Dompet', desc: `${rp(total)} di ${app.accounts.length} dompet aktif${app.archivedAccounts.length ? ` · ${app.archivedAccounts.length} tersembunyi` : ''}` },
    { path: '/lainnya/kalkulator', icon: 'calculator', title: 'Kalkulator', desc: 'Biasa dan dana darurat' },
    { path: '/lainnya/profil', icon: 'user', title: 'Profil', desc: app.settings.user_name ? `${app.settings.user_name} · foto, nama, motivasi` : 'Foto, nama, motivasi / visi misi' },
    { path: '/lainnya/pengaturan', icon: 'settings', title: 'Pengaturan', desc: 'Rasio, pengingat, tema, kunci aplikasi' },
    { path: '/lainnya/cadangan', icon: 'download', title: 'Cadangkan dan pulihkan', desc: last ? `Terakhir: ${dateShort(new Date(last).toISOString().slice(0, 10))}` : 'Belum pernah dicadangkan' },
  ]);
</script>

{#if help.open}
  <Bantuan />
{:else}
  <AppBar title="Lainnya" />
  <main class="screen stack">
    {#if old}<Banner kind="warning" title={last === null ? 'Belum pernah dicadangkan' : `Sudah ${daysSince(last)} hari tanpa cadangan`}>Data hanya ada di perangkat ini. Simpan salinannya agar aman bila aplikasi terhapus.</Banner>{/if}
    <div class="list">
      {#each items as it (it.path)}
        <a class="setting" href={'#' + it.path} data-testid={'menu-' + it.path.split('/').pop()}>
          <span class="setting__icon"><Icon name={it.icon} /></span>
          <span class="setting__text"><span class="setting__title">{it.title}</span><span class="setting__desc">{it.desc}</span></span>
          <span class="setting__trail"><Icon name="chevron-right" /></span>
        </a>
      {/each}
      <button type="button" class="setting" onclick={() => openHelp('')} data-testid="menu-bantuan">
        <span class="setting__icon"><Icon name="info" /></span>
        <span class="setting__text"><span class="setting__title">Bantuan &amp; konsep</span><span class="setting__desc">Kuota 50/30/20, tabungan, tagihan, cadangan &amp; PIN</span></span>
        <span class="setting__trail"><Icon name="chevron-right" /></span>
      </button>
    </div>
  </main>
{/if}
