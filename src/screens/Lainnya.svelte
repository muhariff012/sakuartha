<script>
  import AppBar from '../components/AppBar.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import Bantuan from './Bantuan.svelte';
  import { app, help, openHelp } from '../lib/state.svelte.js';
  import { rp, daysSince, dateShort } from '../lib/format.js';
  import { t } from '../lib/i18n.js';
  const L = $derived(t(app.settings.locale));

  const last = $derived(app.settings.last_backup_at);
  const old = $derived(last === null || daysSince(last) >= app.settings.notify_backup_days);
  const total = $derived(app.accounts.reduce((s, a) => s + a.balance, 0));
  const items = $derived([
    { path: '/riwayat', icon: 'list', title: L.moreHistory, desc: L.moreHistoryDesc },
    { path: '/lainnya/dompet', icon: 'wallet', title: L.moreWallets, desc: `${rp(total)} ${L.moreWalletsIn} ${app.accounts.length} ${L.moreWalletsActive}${app.archivedAccounts.length ? ` · ${app.archivedAccounts.length} ${L.moreHidden}` : ''}` },
    { path: '/lainnya/kalkulator', icon: 'calculator', title: L.moreCalculator, desc: L.moreCalculatorDesc },
    { path: '/lainnya/profil', icon: 'user', title: L.moreProfile, desc: app.settings.user_name ? `${app.settings.user_name} · ${L.moreProfileNamed}` : L.moreProfileDesc },
    { path: '/lainnya/pengaturan', icon: 'settings', title: L.settings, desc: L.moreSettingsDesc },
    { path: '/lainnya/cadangan', icon: 'download', title: L.moreBackup, desc: last ? `${L.moreBackupLast} ${dateShort(new Date(last).toISOString().slice(0, 10))}` : L.moreBackupNever },
  ]);
</script>

{#if help.open}
  <Bantuan />
{:else}
  <AppBar title={L.navMore} />
  <main class="screen stack">
    {#if old}<Banner kind="warning" title={last === null ? L.moreBackupWarnNever : `${daysSince(last)} ${L.moreBackupWarnDays}`}>{L.moreBackupWarnBody}</Banner>{/if}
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
        <span class="setting__text"><span class="setting__title">{L.help}</span><span class="setting__desc">{L.helpDesc}</span></span>
        <span class="setting__trail"><Icon name="chevron-right" /></span>
      </button>
    </div>
  </main>
{/if}
