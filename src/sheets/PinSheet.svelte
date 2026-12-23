<script>
  import Sheet from '../components/Sheet.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, refreshLock } from '../lib/state.svelte.js';
  import { closeSheet, toast } from '../lib/ui.svelte.js';
  import { go } from '../lib/router.svelte.js';
  import { digitsOf, daysSince } from '../lib/format.js';

  const enabled = app.lock.enabled;
  const lastBackup = app.settings.last_backup_at;
  let oldPin = $state(''), pin = $state(''), again = $state(''), error = $state(''), saving = $state(false);
  let ack = $state(false);
  // PIN pertama kali + belum pernah cadangan: wajib cadangan dulu atau konfirmasi risiko eksplisit.
  const needsAck = $derived(!enabled && !lastBackup);
  const clean = (e, set) => { const d = digitsOf(e.currentTarget.value).slice(0, 6); e.currentTarget.value = d; set(d); };

  async function save() {
    error = '';
    if (!/^\d{4,6}$/.test(pin)) { error = 'PIN harus 4 sampai 6 angka.'; return; }
    if (pin !== again) { error = 'Kedua PIN harus sama.'; return; }
    if (needsAck && !ack) { error = 'Buat cadangan dulu, atau centang pernyataan paham risiko di bawah.'; return; }
    saving = true;
    try { await api.setPin(pin, enabled ? oldPin : undefined, ack); await refreshLock(); closeSheet(); toast(enabled ? 'PIN diganti.' : 'Kunci aplikasi aktif.'); }
    catch (e) { error = friendly(e); } finally { saving = false; }
  }
  async function turnOff() {
    error = '';
    try { await api.clearPin(oldPin); await refreshLock(); closeSheet(); toast('Kunci aplikasi dimatikan.'); } catch (e) { error = friendly(e); }
  }
  function backupFirst() { closeSheet(); go('/lainnya/cadangan'); }
</script>

<Sheet title={enabled ? 'Kunci aplikasi' : 'Aktifkan kunci aplikasi'}>
  <p class="hint">PIN hanya menahan orang lain membuka aplikasi. Data di HP tidak dienkripsi. Aplikasi terkunci ulang bila ditinggal di latar belakang lebih dari 30 detik — formulir yang belum disimpan akan hilang, jadi simpan dulu sebelum berpindah aplikasi.</p>
  {#if needsAck}
    <Banner kind="warning" title="Kamu belum pernah mencadangkan data">
      Kalau PIN lupa dan tidak ada cadangan, satu-satunya jalan adalah menghapus data aplikasi — semua catatan hilang. Buat cadangan dulu (disarankan), atau nyatakan paham risikonya.
    </Banner>
    <button type="button" class="btn btn--secondary btn--block" onclick={backupFirst}><Icon name="download" size="icon--sm" />Cadangkan dulu</button>
    <label class="setting row--static" for="pin-ack">
      <input id="pin-ack" class="switch" type="checkbox" bind:checked={ack} />
      <span class="setting__text">
        <span class="setting__title">Saya paham risikonya</span>
        <span class="setting__desc">Lupa PIN tanpa cadangan berarti data tidak bisa dibuka lagi. Aktifkan PIN sekarang juga.</span>
      </span>
    </label>
  {:else if !enabled}
    <p class="hint">Cadangan terakhir {daysSince(lastBackup)} hari lalu. Bila PIN lupa, hapus data aplikasi lalu pulihkan dari cadangan itu.</p>
  {/if}
  {#if enabled}<div class="field"><label class="field__label" for="pin-old">PIN saat ini</label><input id="pin-old" class="input" type="password" inputmode="numeric" autocomplete="off" maxlength="6" oninput={(e) => clean(e, (v) => (oldPin = v))} /></div>{/if}
  <div class="field"><label class="field__label" for="pin-new">{enabled ? 'PIN baru' : 'PIN (4 sampai 6 angka)'}</label><input id="pin-new" class="input" type="password" inputmode="numeric" autocomplete="off" maxlength="6" oninput={(e) => clean(e, (v) => (pin = v))} /></div>
  <div class="field"><label class="field__label" for="pin-again">Ulangi PIN</label><input id="pin-again" class="input" type="password" inputmode="numeric" autocomplete="off" maxlength="6" oninput={(e) => clean(e, (v) => (again = v))} /></div>
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  {#if enabled}<button type="button" class="btn btn--ghost" onclick={turnOff}><Icon name="lock" size="icon--sm" />Matikan kunci (butuh PIN saat ini)</button>{/if}
  {#snippet footer()}<button type="button" class="btn btn--lg btn--block" aria-busy={saving} disabled={needsAck && !ack} onclick={save}>{enabled ? 'Ganti PIN' : 'Aktifkan PIN'}</button>{/snippet}
</Sheet>
