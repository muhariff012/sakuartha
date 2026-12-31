<script>
  import AppBar from '../components/AppBar.svelte';
  import Segmented from '../components/Segmented.svelte';
  import RatioEditor from '../components/RatioEditor.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, setSetting, bump, openHelp, load } from '../lib/state.svelte.js';
  import { go } from '../lib/router.svelte.js';
  import { openSheet, toast } from '../lib/ui.svelte.js';
  import { BUCKETS } from '../lib/meta.js';
  import { t, LANGUAGES } from '../lib/i18n.js';
  import { notifyPermission, requestNotifyPermission, sendSystemNotification } from '../lib/notify.js';
  import { saveText, saveBytes, stamp } from '../lib/files.js';
  import { fetchUsdIdrRate } from '../lib/fx.js';
  import { applyCurrency } from '../lib/state.svelte.js';

  let ratio = $state({ need: app.settings.ratio_need, want: app.settings.ratio_want, save: app.settings.ratio_save });
  let theme = $state(app.settings.theme), error = $state('');
  let language = $state(app.settings.locale === 'en-US' ? 'en-US' : 'id-ID');
  const L = $derived(t(app.settings.locale));
  const total = $derived(ratio.need + ratio.want + ratio.save);
  const dirty = $derived(ratio.need !== app.settings.ratio_need || ratio.want !== app.settings.ratio_want || ratio.save !== app.settings.ratio_save);
  async function saveRatio() {
    error = '';
    try { app.settings = await api.setRatio(ratio.need, ratio.want, ratio.save); bump(); toast(L.ratioSaved); } catch (e) { error = friendly(e); }
  }
  async function changeTheme(v) { try { await setSetting('theme', v); } catch (e) { error = friendly(e); } }
  async function changeLanguage(v) { try { await setSetting('locale', v); language = v; bump(); } catch (e) { error = friendly(e); } }

  // Mata uang tampilan: Rupiah bawaan. Memilih USD wajib online dulu (alert
  // konfirmasi) agar kurs akurat; gagal mengambil kurs = tetap Rupiah.
  let currency = $state(app.settings.currency === 'USD' ? 'USD' : 'IDR');
  let fxDlg, fxBusy = $state(false), fxError = $state('');
  async function applyRate() {
    const { rate, date, source } = await fetchUsdIdrRate();
    await setSetting('fx_rate', String(rate));
    await setSetting('fx_updated_at', date);
    await setSetting('fx_source', source);
    applyCurrency(); bump();
    toast(`${L.fxUpdated}: 1 USD = Rp${new Intl.NumberFormat(language).format(rate)} (${source}, ${date}).`);
  }
  async function changeCurrency(v) {
    fxError = '';
    if (v === 'IDR') {
      try { await setSetting('currency', 'IDR'); currency = 'IDR'; applyCurrency(); bump(); }
      catch (e) { currency = app.settings.currency; fxError = friendly(e); }
      return;
    }
    currency = app.settings.currency === 'USD' ? 'USD' : 'IDR'; // belum berubah sampai kurs berhasil
    fxDlg?.showModal();
  }
  async function confirmUsdOnline() {
    fxBusy = true; fxError = '';
    try {
      await applyRate();
      await setSetting('currency', 'USD');
      currency = 'USD'; applyCurrency(); bump();
      fxDlg?.close();
    } catch { fxError = L.fxFailed; }
    finally { fxBusy = false; }
  }
  async function refreshRate() {
    fxBusy = true; fxError = '';
    try { await applyRate(); } catch { fxError = L.fxFailed; }
    finally { fxBusy = false; }
  }

  // Notifikasi lokal opt-in (default mati). Izin hanya diminta saat pengguna menyalakan.
  let notifyOn = $state(app.settings.notify_enabled);
  let backupDays = $state(String(app.settings.notify_backup_days));
  let quotaPct = $state(String(app.settings.notify_quota_pct));
  let permState = $state('default');
  notifyPermission().then((v) => (permState = v));
  async function toggleNotify(e) {
    const on = e.currentTarget.checked;
    error = '';
    try {
      if (on) permState = await requestNotifyPermission(); // izin hanya diminta saat menyalakan
      await setSetting('notify_enabled', on ? '1' : '0');
      notifyOn = on;
      toast(on ? 'Pengingat notifikasi aktif.' : 'Pengingat notifikasi mati. Pengingat di Beranda tetap tampil.');
    } catch (err) { notifyOn = app.settings.notify_enabled; error = friendly(err); }
  }
  async function changeBackupDays() { try { await setSetting('notify_backup_days', backupDays); bump(); } catch (e) { error = friendly(e); } }
  async function changeQuotaPct() { try { await setSetting('notify_quota_pct', quotaPct); bump(); } catch (e) { error = friendly(e); } }
  async function testNotification() {
    const ok = await sendSystemNotification('Pengingat SakuArtha aktif', 'Tagihan, kuota, dan cadangan akan diingatkan dari perangkat ini, tanpa internet.');
    if (!ok) toast('Notifikasi uji tidak bisa dikirim di perangkat ini.');
  }
  function learn(topic) { openHelp(topic); go('/lainnya'); }

  // Reset data: dua tahap. Tahap 1 memperingatkan + menawarkan unduh backup/Excel dulu;
  // tahap 2 konfirmasi paham (centang + ketik RESET) sebelum backend benar-benar menghapus.
  let resetDlg, resetStep = $state(1), understood = $state(false), typed = $state('');
  let resetBusy = $state(false), resetError = $state(''), downloaded = $state('');
  function openReset() {
    resetStep = 1; understood = false; typed = ''; resetError = ''; downloaded = '';
    resetDlg?.showModal();
  }
  function closeReset() { if (!resetBusy) resetDlg?.close(); }
  async function downloadBackupFirst() {
    resetBusy = true; resetError = '';
    try {
      const out = await api.exportBackup();
      if (await saveText(`sakuartha-sebelum-reset-${stamp()}.json`, out.json, 'json', 'Cadangan')) {
        const r = await api.markBackupDone();
        app.settings = { ...app.settings, last_backup_at: r.last_backup_at };
        downloaded = 'Backup tersimpan. Berkas itu bisa dipulihkan lagi nanti dari Lainnya → Cadangkan dan pulihkan.';
      }
    } catch (e) { resetError = friendly(e); } finally { resetBusy = false; }
  }
  async function downloadExcelFirst() {
    resetBusy = true; resetError = '';
    try {
      const out = await api.exportExcel({});
      if (await saveBytes(`laporan-sakuartha-sebelum-reset-${stamp()}.xlsx`, out.base64, 'xlsx', 'Excel'))
        downloaded = `Laporan Excel tersimpan (${out.rows} transaksi). Excel hanya untuk dibaca; untuk memulihkan data pakai berkas backup.`;
    } catch (e) { resetError = friendly(e); } finally { resetBusy = false; }
  }
  async function doReset() {
    if (!understood || typed.trim() !== 'RESET' || resetBusy) return;
    resetBusy = true; resetError = '';
    try {
      await api.resetData();
      resetDlg?.close();
      await load(); bump();
      toast('Data sudah direset. Selamat mulai lagi dari awal.');
    } catch (e) { resetError = friendly(e); } finally { resetBusy = false; }
  }
</script>

<AppBar title={L.settings} back="/lainnya" />
<main class="screen stack">
  <section class="stack-8">
    <div class="section"><h2 class="section__title">{L.ratio}</h2></div>
    <p class="hint">
      {L.ratioHint}
      {L.needs}: {BUCKETS.need.examples} {L.wants}: {BUCKETS.want.examples}
      {L.savingsNote}
      <button type="button" class="btn btn--ghost" onclick={() => learn('kuota')}>{L.learn}</button>
    </p>
    <RatioEditor bind:ratio />
    {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
    <button type="button" class="btn btn--block" disabled={total !== 100 || !dirty} onclick={saveRatio} data-testid="save-ratio">{L.saveRatio}</button>
  </section>

  <section class="stack-8" aria-label={L.reminders}>
    <div class="section"><h2 class="section__title">{L.reminders}</h2></div>
    <p class="hint">{L.remindersHint}</p>
    <div class="list">
      <label class="setting" for="notify-on">
        <span class="setting__icon"><Icon name="bell" /></span>
        <span class="setting__text">
          <span class="setting__title">{L.notifyTitle}</span>
          <span class="setting__desc">{notifyOn ? L.on : L.off} · {L.notifyDesc}</span>
        </span>
        <input id="notify-on" class="switch" type="checkbox" checked={notifyOn} onchange={toggleNotify} data-testid="notify-toggle" />
      </label>
    </div>
    {#if notifyOn && permState === 'denied'}
      <Banner kind="warning" title="Izin notifikasi ditolak">
        Sistem menolak notifikasi untuk aplikasi ini. Pengingat tetap tampil di Beranda. Untuk mengizinkan, buka pengaturan aplikasi di perangkat lalu izinkan notifikasi.
      </Banner>
    {:else if notifyOn && permState === 'unsupported'}
      <Banner kind="info" title="Notifikasi sistem belum tersedia di perangkat ini">
        Pengingat tetap tampil di Beranda setiap kamu membuka aplikasi. Pilihanmu tersimpan dan akan berlaku bila notifikasi sistem tersedia.
      </Banner>
    {/if}
    <div class="two-col">
      <div class="field">
        <label class="field__label" for="notify-quota">{L.quotaAt}</label>
        <div class="select"><select id="notify-quota" class="input" bind:value={quotaPct} onchange={changeQuotaPct}>
          <option value="80">80% {L.used}</option><option value="90">90% {L.used}</option><option value="100">100% ({L.full})</option>
        </select><Icon name="chevron-down" /></div>
      </div>
      <div class="field">
        <label class="field__label" for="notify-backup">{L.backupAfter}</label>
        <div class="select"><select id="notify-backup" class="input" bind:value={backupDays} onchange={changeBackupDays}>
          <option value="7">7 {L.days}</option><option value="14">14 {L.days}</option><option value="30">30 {L.days}</option>
        </select><Icon name="chevron-down" /></div>
      </div>
    </div>
    <p class="hint">{L.billsHint}</p>
    {#if notifyOn && permState === 'granted'}
      <button type="button" class="btn btn--secondary" onclick={testNotification}><Icon name="bell" size="icon--sm" />{L.testNotify}</button>
    {/if}
  </section>

  <section class="stack-8">
    <div class="section"><h2 class="section__title">{L.appearance}</h2></div>
    <Segmented label={L.theme} bind:value={theme} onchange={changeTheme} options={[{ value: 'system', label: L.themeSystem }, { value: 'light', label: L.themeLight }, { value: 'dark', label: L.themeDark }]} />
    <Segmented label={L.language} bind:value={language} onchange={changeLanguage} options={LANGUAGES} />
    <p class="hint">{L.languageHint}</p>
  </section>
  <section class="stack-8">
    <div class="section"><h2 class="section__title">{L.general}</h2></div>
    <div class="list">
      <div class="setting row--static"><span class="setting__icon"><Icon name="cash" /></span><span class="setting__text"><span class="setting__title">{L.currency}</span><span class="setting__desc">{currency === 'USD' ? L.currencyUsd : L.currencyIdr}</span></span></div>
      <button type="button" class="setting" onclick={() => openSheet('pin')}>
        <span class="setting__icon"><Icon name="lock" /></span>
        <span class="setting__text">
          <span class="setting__title">{L.appLock}</span>
          <span class="setting__desc">{app.lock.enabled ? L.lockOn : L.off}</span>
        </span>
        <span class="setting__trail"><Icon name="chevron-right" /></span>
      </button>
      <button type="button" class="setting" onclick={() => learn('')}>
        <span class="setting__icon"><Icon name="info" /></span>
        <span class="setting__text"><span class="setting__title">{L.help}</span><span class="setting__desc">{L.helpDesc}</span></span>
        <span class="setting__trail"><Icon name="chevron-right" /></span>
      </button>
    </div>
    <Segmented label={L.currency} bind:value={currency} onchange={changeCurrency}
      options={[{ value: 'IDR', label: L.currencyIdr }, { value: 'USD', label: L.currencyUsd }]} />
    <p class="hint">{L.currencyHint}</p>
    {#if app.settings.fx_rate > 0}
      <p class="hint" data-testid="fx-rate">{L.fxRate}: 1 USD = Rp{new Intl.NumberFormat(language).format(app.settings.fx_rate)}
        · {L.fxSource}: {app.settings.fx_source} · {app.settings.fx_updated_at}</p>
    {/if}
    {#if currency === 'USD'}
      <button type="button" class="btn btn--secondary" disabled={fxBusy} onclick={refreshRate} data-testid="fx-refresh">
        <Icon name="repeat" size="icon--sm" />{fxBusy ? L.fxFetching : L.fxRefresh}
      </button>
    {/if}
    {#if fxError}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{fxError}</div>{/if}
  </section>
  <section class="stack-8" aria-label={L.reset}>
    <div class="section"><h2 class="section__title">{L.reset}</h2></div>
    <p class="hint">{L.resetHint}</p>
    <button type="button" class="btn btn--danger btn--block" onclick={openReset} data-testid="open-reset"><Icon name="trash" size="icon--sm" />{L.resetAll}</button>
  </section>
</main>

<dialog class="dialog" bind:this={fxDlg} aria-labelledby="fx-title" data-testid="fx-online-dialog"
  oncancel={(e) => { e.preventDefault(); if (!fxBusy) fxDlg?.close(); }}>
  <h2 class="dialog__title" id="fx-title">{L.fxOnlineTitle}</h2>
  <p class="muted">{L.fxOnlineBody}</p>
  {#if fxError}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{fxError}</div>{/if}
  <div class="dialog__actions">
    <button type="button" class="btn btn--secondary" disabled={fxBusy} onclick={() => fxDlg?.close()}>{L.fxCancel}</button>
    <button type="button" class="btn" disabled={fxBusy} aria-busy={fxBusy} onclick={confirmUsdOnline} data-testid="fx-confirm">
      {fxBusy ? L.fxFetching : L.fxOnlineOk}
    </button>
  </div>
</dialog>

<dialog class="dialog reset-dialog" bind:this={resetDlg} aria-labelledby="reset-title"
  oncancel={(e) => { e.preventDefault(); closeReset(); }}>
  {#if resetStep === 1}
    <h2 class="dialog__title" id="reset-title">Reset semua data?</h2>
    <Banner kind="danger" title="Data akan hilang permanen">
      Semua transaksi, saldo dompet, tujuan tabungan, tagihan, kategori, foto bukti struk, foto profil, nama, motivasi, dan PIN di perangkat ini akan dihapus dan <strong>tidak bisa dikembalikan</strong> dari aplikasi. Cadangan darurat di perangkat ini ikut dihapus.
    </Banner>
    <p class="muted">Sebelum lanjut, unduh dulu salinannya. Berkas yang sudah kamu unduh tidak ikut terhapus.</p>
    <div class="stack-8">
      <button type="button" class="btn btn--secondary btn--lg btn--block" disabled={resetBusy} onclick={downloadBackupFirst}>
        <Icon name="download" size="icon--sm" />Unduh backup (.json)
      </button>
      <button type="button" class="btn btn--secondary btn--lg btn--block" disabled={resetBusy} onclick={downloadExcelFirst}>
        <Icon name="file-down" size="icon--sm" />Unduh laporan Excel (.xlsx)
      </button>
    </div>
    <p class="hint">Backup di sini tanpa kata sandi. Bila ingin terenkripsi, batalkan lalu buat di Lainnya → Cadangkan dan pulihkan.</p>
    {#if downloaded}<p class="hint" role="status">{downloaded}</p>{/if}
    {#if resetError}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{resetError}</div>{/if}
    <div class="dialog__actions">
      <button type="button" class="btn btn--secondary" disabled={resetBusy} onclick={closeReset}>Batal</button>
      <button type="button" class="btn btn--danger" disabled={resetBusy} onclick={() => { resetStep = 2; resetError = ''; }}>Lanjut reset</button>
    </div>
  {:else}
    <h2 class="dialog__title" id="reset-title">Konfirmasi terakhir</h2>
    <p class="muted">Setelah ini aplikasi kembali ke layar awal seperti baru dipasang (tema tetap). Pastikan backup/Excel yang kamu butuhkan sudah terunduh.</p>
    <label class="reset-understood" for="reset-understood">
      <input id="reset-understood" type="checkbox" bind:checked={understood} />
      <span>Saya paham semua data di perangkat ini akan hilang permanen.</span>
    </label>
    <div class="field">
      <label class="field__label" for="reset-type">Ketik RESET untuk mengaktifkan tombol hapus</label>
      <input id="reset-type" class="input" bind:value={typed} autocomplete="off" autocapitalize="characters" placeholder="RESET" />
    </div>
    {#if resetError}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{resetError}</div>{/if}
    <div class="dialog__actions">
      <button type="button" class="btn btn--secondary" disabled={resetBusy} onclick={() => (resetStep = 1)}>Kembali</button>
      <button type="button" class="btn btn--secondary" disabled={resetBusy} onclick={closeReset}>Batal</button>
      <button type="button" class="btn btn--danger" disabled={!understood || typed.trim() !== 'RESET' || resetBusy}
        aria-busy={resetBusy} onclick={doReset}>{resetBusy ? 'Mereset…' : 'Ya, reset sekarang'}</button>
    </div>
  {/if}
</dialog>

<style>
  .reset-dialog { max-width: min(92vw, 480px); }
  .reset-dialog .stack-8 { display: grid; gap: var(--space-8); }
  .reset-understood { display: flex; gap: var(--space-8); align-items: flex-start; cursor: pointer;
    font: var(--fw-sm) var(--fs-sm) / var(--lh-sm) var(--font-sans); }
  .reset-understood input { width: 22px; height: 22px; flex: none; accent-color: #d92d20; }
</style>
