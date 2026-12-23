<script>
  import AppBar from '../components/AppBar.svelte';
  import Banner from '../components/Banner.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, bump, load, refreshAccounts } from '../lib/state.svelte.js';
  import { askConfirm, toast } from '../lib/ui.svelte.js';
  import { saveText, pickText, stamp } from '../lib/files.js';
  import { daysSince, dateShort } from '../lib/format.js';

  let busy = $state(false), error = $state('');
  // Cadangan terenkripsi: kata sandi hanya dipakai untuk berkas ini, tidak disimpan di mana pun.
  let encrypt = $state(false), password = $state(''), password2 = $state(''), pwError = $state('');
  // Berkas terenkripsi yang sedang menunggu kata sandi untuk dipulihkan.
  let pendingRestore = $state(null), restorePassword = $state(''), restorePwError = $state('');

  // Deteksi berkas terenkripsi dari isi JSON-nya, tanpa mengubah apa pun.
  function looksEncrypted(text) {
    try {
      const o = JSON.parse(text);
      if (!o || typeof o !== 'object') return false;
      if (o.encrypted === true) return true;
      const marker = String(o.format ?? o.type ?? o.kind ?? '').toLowerCase();
      if (marker.includes('encrypt') || marker.includes('terenkripsi')) return true;
      if (['ciphertext', 'cipher', 'encrypted_data', 'data_terenkripsi'].some((k) => k in o)) return true;
      return 'salt' in o && ('nonce' in o || 'iv' in o);
    } catch { return false; }
  }
  const last = $derived(app.settings.last_backup_at);
  const snapshotLabel = (name) => name === 'pre-restore.db'
    ? 'Data sebelum pemulihan terakhir'
    : `Data sebelum pembaruan aplikasi (${name.replace('pre-migrate-v', 'versi ').replace('.db', '')})`;

  async function backup() {
    pwError = '';
    if (encrypt) {
      if (password.length < 6) { pwError = 'Kata sandi minimal 6 karakter. Pakai yang mudah kamu ingat, tapi sulit ditebak orang lain.'; return; }
      if (password !== password2) { pwError = 'Kata sandi dan ulangannya tidak sama. Periksa lagi, pelan-pelan saja.'; return; }
    }
    busy = true; error = '';
    try {
      const out = await api.exportBackup(encrypt ? password : undefined);
      if (await saveText(`sakuartha-${stamp()}.json`, out.json, 'json', 'Cadangan')) {
        const r = await api.markBackupDone();
        app.settings = { ...app.settings, last_backup_at: r.last_backup_at };
        bump();
        const n = out.counts?.transactions;
        toast(encrypt
          ? `Cadangan terenkripsi tersimpan${n != null ? ` (${n} transaksi)` : ''}. Ingat kata sandinya — tanpa itu berkas ini tidak bisa dibuka.`
          : `Cadangan tersimpan${n != null ? ` (${n} transaksi)` : ''}.`);
        password = ''; password2 = '';
      }
    } catch (e) { error = friendly(e); } finally { busy = false; }
  }
  function confirmRestore(summary, run) {
    askConfirm({
      title: 'Pulihkan data dari cadangan?',
      text: `Cadangan berisi ${summary.counts.transactions} transaksi, ${summary.counts.accounts} dompet, ${summary.counts.savings_goals} tujuan, dan ${summary.counts.bills} tagihan. Data di perangkat ini akan DIGANTI. Data saat ini disimpan dulu sebagai cadangan darurat di perangkat ini, yang bisa kamu pulihkan lagi dari bagian "Cadangan darurat" di halaman ini.`,
      confirmLabel: 'Pulihkan', danger: true,
      onconfirm: async () => {
        try { await run(); await load(); bump(); toast('Data berhasil dipulihkan.'); }
        catch (e) { error = friendly(e); }
      },
    });
  }
  async function restore() {
    error = ''; pendingRestore = null; restorePassword = ''; restorePwError = '';
    try {
      const text = await pickText('json', 'Cadangan');
      if (text === null) return;
      if (looksEncrypted(text)) { pendingRestore = text; return; }
      try {
        const s = await api.validateBackup(text);
        confirmRestore(s, () => api.importBackup(text));
      } catch (e) {
        // Format terenkripsi yang tidak terdeteksi dari isi: backend yang memberi tahu.
        if (/kata sandi|terenkripsi|password|encrypted/i.test(friendly(e))) pendingRestore = text;
        else throw e;
      }
    } catch (e) { error = friendly(e); }
  }
  async function restoreEncrypted() {
    restorePwError = '';
    if (!restorePassword) { restorePwError = 'Isi kata sandi yang kamu pakai saat membuat cadangan ini.'; return; }
    const text = pendingRestore, pw = restorePassword;
    try {
      const s = await api.validateBackup(text, pw);
      pendingRestore = null; restorePassword = '';
      confirmRestore(s, () => api.importBackup(text, pw));
    } catch (e) {
      restorePwError = /kata sandi|terenkripsi|password|encrypted|decrypt/i.test(friendly(e))
        ? 'Kata sandi tidak cocok untuk berkas ini. Coba lagi — datamu belum diubah sama sekali.'
        : friendly(e);
    }
  }
  async function restoreSnapshot(snap) {
    error = '';
    try {
      const s = await api.validateSnapshot(snap.name);
      confirmRestore(s, () => api.importSnapshot(snap.name));
    } catch (e) { error = friendly(e); }
  }
  $effect(() => { refreshAccounts().catch(() => {}); });
</script>

<AppBar title="Cadangkan dan pulihkan" back="/lainnya" />
<main class="screen stack">
  <p class="hint">Semua data tersimpan hanya di perangkat ini. Tanpa cadangan, data hilang bila aplikasi dihapus atau perangkat rusak. Berkas cadangan milikmu sepenuhnya. Tanpa enkripsi, siapa pun yang memegang berkasnya bisa membaca isinya — aktifkan <strong>enkripsi kata sandi</strong> di bawah bila berkasnya akan disimpan di tempat yang bisa diakses orang lain.</p>
  <div class="card stack-8">
    <div class="section__title">Cadangan terakhir</div>
    <p data-testid="last-backup">{last ? `${dateShort(new Date(last).toISOString().slice(0, 10))} (${daysSince(last)} hari lalu)` : 'Belum pernah'}</p>
    {#if !last || daysSince(last) >= app.settings.notify_backup_days}
      <p class="hint">Sudah waktunya mencadangkan lagi (pengingat setiap {app.settings.notify_backup_days} hari, bisa diubah di Pengaturan).</p>
    {/if}
    <label class="setting row--static" for="backup-encrypt">
      <span class="setting__text">
        <span class="setting__title">Enkripsi dengan kata sandi</span>
        <span class="setting__desc">Isi berkas dikunci kata sandi, jadi tidak bisa dibaca orang lain yang memegang berkasnya.</span>
      </span>
      <input id="backup-encrypt" class="switch" type="checkbox" bind:checked={encrypt} />
    </label>
    {#if encrypt}
      <div class="field">
        <label class="field__label" for="backup-pw">Kata sandi cadangan</label>
        <input id="backup-pw" class="input" type="password" bind:value={password} autocomplete="new-password" placeholder="Minimal 6 karakter" />
      </div>
      <div class="field">
        <label class="field__label" for="backup-pw2">Ulangi kata sandi</label>
        <input id="backup-pw2" class="input" type="password" bind:value={password2} autocomplete="new-password" placeholder="Ketik sekali lagi" />
      </div>
      <Banner kind="warning" title="Lupa kata sandi = cadangan tidak bisa dipulihkan">
        Kata sandi ini tidak disimpan di aplikasi dan tidak bisa direset siapa pun. Catat di tempat aman yang terpisah dari berkas cadangannya.
      </Banner>
    {/if}
    {#if pwError}<span class="err" role="alert"><Icon name="alert" size="icon--sm" />{pwError}</span>{/if}
    <button type="button" class="btn btn--lg btn--block" aria-busy={busy} onclick={backup} data-testid="do-backup"><Icon name="download" size="icon--sm" />{encrypt ? 'Cadangkan terenkripsi' : 'Cadangkan sekarang'}</button>
  </div>
  <div class="card stack-8">
    <div class="section__title">Pulihkan dari berkas</div>
    <p class="hint">Pilih berkas cadangan (.json) yang dibuat aplikasi ini. Berkas diperiksa dulu sebelum apa pun diubah; berkas rusak ditolak dan datamu tidak berubah. Cadangan lama tanpa enkripsi tetap bisa dipulihkan; cadangan terenkripsi akan meminta kata sandinya.</p>
    <button type="button" class="btn btn--secondary btn--lg btn--block" onclick={restore} data-testid="do-restore"><Icon name="upload" size="icon--sm" />Pulihkan dari berkas</button>
    {#if pendingRestore}
      <div class="field">
        <label class="field__label" for="restore-pw">Kata sandi cadangan ini</label>
        <input id="restore-pw" class="input" type="password" bind:value={restorePassword} autocomplete="current-password" placeholder="Kata sandi saat cadangan dibuat" />
        <span class="hint">Berkas ini terenkripsi. Isi kata sandinya untuk membuka dan memeriksa isinya — data di perangkat ini belum diubah.</span>
        {#if restorePwError}<span class="err" role="alert"><Icon name="alert" size="icon--sm" />{restorePwError}</span>{/if}
      </div>
      <div class="two-col">
        <button type="button" class="btn btn--lg" onclick={restoreEncrypted}><Icon name="lock" size="icon--sm" />Buka cadangan</button>
        <button type="button" class="btn btn--secondary btn--lg" onclick={() => { pendingRestore = null; restorePassword = ''; restorePwError = ''; }}>Batal</button>
      </div>
    {/if}
  </div>
  <section class="card stack-8" aria-label="Cadangan darurat di perangkat ini">
    <div class="section__title">Cadangan darurat di perangkat ini</div>
    {#if app.snapshots.length}
      <p class="hint">Salinan otomatis yang dibuat sebelum pemulihan atau pembaruan aplikasi. Pulihkan bila pemulihan terakhir ternyata keliru. Memulihkan salah satunya menyimpan data saat ini sebagai cadangan darurat baru, jadi kamu bisa bertukar kembali.</p>
      <div class="list">
        {#each app.snapshots as snap (snap.name)}
          <div class="setting row--static">
            <span class="setting__icon"><Icon name="repeat" /></span>
            <span class="setting__text">
              <span class="setting__title">{snapshotLabel(snap.name)}</span>
              <span class="setting__desc">{dateShort(new Date(snap.modified_ms).toISOString().slice(0, 10))} · {Math.max(1, Math.round(snap.size_bytes / 1024))} KB</span>
            </span>
            <button type="button" class="btn btn--secondary" onclick={() => restoreSnapshot(snap)}>Pulihkan</button>
          </div>
        {/each}
      </div>
    {:else}
      <p class="hint">Belum ada. Cadangan darurat dibuat otomatis sebelum kamu memulihkan berkas cadangan atau sebelum aplikasi memperbarui format data — lalu muncul di sini untuk dipulihkan.</p>
    {/if}
  </section>
  {#if error}<Banner kind="danger" title="Tidak berhasil" role="alert">{error}</Banner>{/if}
</main>
