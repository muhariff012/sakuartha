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
  import { notifyPermission, requestNotifyPermission, sendSystemNotification } from '../lib/notify.js';
  import { saveText, saveBytes, stamp } from '../lib/files.js';

  let ratio = $state({ need: app.settings.ratio_need, want: app.settings.ratio_want, save: app.settings.ratio_save });
  let theme = $state(app.settings.theme), error = $state('');
  const total = $derived(ratio.need + ratio.want + ratio.save);
  const dirty = $derived(ratio.need !== app.settings.ratio_need || ratio.want !== app.settings.ratio_want || ratio.save !== app.settings.ratio_save);
  async function saveRatio() {
    error = '';
    try { app.settings = await api.setRatio(ratio.need, ratio.want, ratio.save); bump(); toast('Rasio disimpan.'); } catch (e) { error = friendly(e); }
  }
  async function changeTheme(v) { try { await setSetting('theme', v); } catch (e) { error = friendly(e); } }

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

<AppBar title="Pengaturan" back="/lainnya" />
<main class="screen stack">
  <section class="stack-8">
    <div class="section"><h2 class="section__title">Rasio anggaran</h2></div>
    <p class="hint">
      Kuota tiap kelompok dihitung dari total pemasukan bulan itu. Totalnya harus 100%.
      Kebutuhan: {BUCKETS.need.examples} Keinginan: {BUCKETS.want.examples}
      Tabungan terisi dari setoran tujuan.
      <button type="button" class="btn btn--ghost" onclick={() => learn('kuota')}>Pelajari konsepnya</button>
    </p>
    <RatioEditor bind:ratio />
    {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
    <button type="button" class="btn btn--block" disabled={total !== 100 || !dirty} onclick={saveRatio} data-testid="save-ratio">Simpan rasio</button>
  </section>

  <section class="stack-8" aria-label="Pengingat dan notifikasi">
    <div class="section"><h2 class="section__title">Pengingat &amp; notifikasi</h2></div>
    <p class="hint">Pengingat tagihan jatuh tempo, kuota hampir habis, dan cadangan berkala selalu tampil di Beranda. Notifikasi sistem bersifat opt-in (mati secara bawaan), dihitung di perangkat ini tanpa internet, dan tiap kejadian hanya diingatkan sekali.</p>
    <div class="list">
      <label class="setting" for="notify-on">
        <span class="setting__icon"><Icon name="bell" /></span>
        <span class="setting__text">
          <span class="setting__title">Notifikasi pengingat</span>
          <span class="setting__desc">{notifyOn ? 'Aktif' : 'Mati'} · izin hanya diminta saat kamu menyalakannya</span>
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
        <label class="field__label" for="notify-quota">Ingatkan kuota pada</label>
        <div class="select"><select id="notify-quota" class="input" bind:value={quotaPct} onchange={changeQuotaPct}>
          <option value="80">80% terpakai</option><option value="90">90% terpakai</option><option value="100">100% (habis)</option>
        </select><Icon name="chevron-down" /></div>
      </div>
      <div class="field">
        <label class="field__label" for="notify-backup">Ingatkan cadangan setelah</label>
        <div class="select"><select id="notify-backup" class="input" bind:value={backupDays} onchange={changeBackupDays}>
          <option value="7">7 hari</option><option value="14">14 hari</option><option value="30">30 hari</option>
        </select><Icon name="chevron-down" /></div>
      </div>
    </div>
    <p class="hint">Tagihan diingatkan 3 hari sebelum jatuh tempo, pada hari jatuh tempo, dan sekali sehari bila terlambat sampai ditandai lunas.</p>
    {#if notifyOn && permState === 'granted'}
      <button type="button" class="btn btn--secondary" onclick={testNotification}><Icon name="bell" size="icon--sm" />Kirim notifikasi uji</button>
    {/if}
  </section>

  <section class="stack-8">
    <div class="section"><h2 class="section__title">Tampilan</h2></div>
    <Segmented label="Tema" bind:value={theme} onchange={changeTheme} options={[{ value: 'system', label: 'Ikuti sistem' }, { value: 'light', label: 'Putih' }, { value: 'dark', label: 'Hitam' }]} />
  </section>
  <section class="stack-8">
    <div class="section"><h2 class="section__title">Umum</h2></div>
    <div class="list">
      <div class="setting row--static"><span class="setting__icon"><Icon name="cash" /></span><span class="setting__text"><span class="setting__title">Mata uang</span><span class="setting__desc">Rupiah (IDR)</span></span></div>
      <button type="button" class="setting" onclick={() => openSheet('pin')}>
        <span class="setting__icon"><Icon name="lock" /></span>
        <span class="setting__text">
          <span class="setting__title">Kunci aplikasi</span>
          <span class="setting__desc">{app.lock.enabled ? 'Aktif: PIN diminta saat dibuka dan setelah 30 detik di latar belakang (formulir belum tersimpan akan hilang)' : 'Mati'}</span>
        </span>
        <span class="setting__trail"><Icon name="chevron-right" /></span>
      </button>
      <button type="button" class="setting" onclick={() => learn('')}>
        <span class="setting__icon"><Icon name="info" /></span>
        <span class="setting__text"><span class="setting__title">Bantuan &amp; konsep</span><span class="setting__desc">Kuota, tabungan, tagihan, cadangan &amp; PIN</span></span>
        <span class="setting__trail"><Icon name="chevron-right" /></span>
      </button>
    </div>
  </section>
  <section class="stack-8" aria-label="Reset data">
    <div class="section"><h2 class="section__title">Reset data</h2></div>
    <p class="hint">Menghapus semua transaksi, dompet, tujuan tabungan, tagihan, kategori, foto bukti struk, profil, dan PIN dari perangkat ini, lalu kembali ke layar awal. Tema Putih/Hitam dipertahankan.</p>
    <button type="button" class="btn btn--danger btn--block" onclick={openReset} data-testid="open-reset"><Icon name="trash" size="icon--sm" />Reset semua data…</button>
  </section>
</main>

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
