<script>
  import AppBar from '../components/AppBar.svelte';
  import Icon from '../components/Icon.svelte';
  import { friendly } from '../lib/api.js';
  import { app, setSetting } from '../lib/state.svelte.js';
  import { toast } from '../lib/ui.svelte.js';
  import { compressPhoto } from '../lib/photo.js';

  let name = $state(app.settings.user_name), motto = $state(app.settings.motto), notes = $state(app.settings.notes);
  // Foto profil: photo = pilihan baru (belum disimpan), photoRemoved = hapus foto lama saat Simpan.
  let photo = $state(null), photoRemoved = $state(false), photoError = $state('');
  let error = $state(''), saving = $state(false);
  let cameraInput, fileInput;
  const preview = $derived(photo ?? (photoRemoved ? '' : app.settings.profile_photo));
  const initial = $derived((name.trim()[0] ?? '?').toUpperCase());

  async function onPhoto(e) {
    const file = e.currentTarget.files?.[0];
    e.currentTarget.value = '';
    if (!file) return;
    photoError = '';
    try {
      // Foto profil cukup 512px: ringan, tetap tajam sebagai avatar, ikut cadangan.
      photo = await compressPhoto(file, { maxSide: 512, quality: 0.8 });
      photoRemoved = false;
    } catch { photoError = 'Foto tidak bisa dibaca. Coba foto lain.'; }
  }
  function removePhoto() { photo = null; photoRemoved = true; photoError = ''; }

  async function save() {
    saving = true; error = '';
    try {
      await setSetting('user_name', name);
      await setSetting('motto', motto);
      await setSetting('notes', notes);
      if (photo) await setSetting('profile_photo', photo);
      else if (photoRemoved) await setSetting('profile_photo', '');
      photo = null; photoRemoved = false;
      toast('Profil disimpan. Sapaan di Beranda ikut berubah.');
    } catch (e) { error = friendly(e); } finally { saving = false; }
  }
</script>

<AppBar title="Profil" back="/lainnya" />
<main class="screen stack">
  <section class="card profile-head" aria-label="Foto dan nama profil">
    {#if preview}
      <img class="profile-photo" src={preview} alt="Foto profil {name || 'pengguna'}" />
    {:else}
      <span class="avatar profile-photo profile-photo--initial" aria-hidden="true">{initial}</span>
    {/if}
    <div class="profile-head__text">
      <strong>{name.trim() || 'Nama belum diisi'}</strong>
      <span class="hint">{motto.trim() || 'Motivasi / visi misi keuanganmu akan tampil di sini dan ringkas di Beranda.'}</span>
    </div>
  </section>

  <div class="field">
    <span class="field__label" id="pf-photo">Foto profil</span>
    <span class="hint">Dari kamera atau galeri. Foto diperkecil otomatis, hanya disimpan di perangkat ini, dan ikut berkas cadangan.</span>
    <div class="two-col" role="group" aria-labelledby="pf-photo">
      {#if preview}
        <button type="button" class="btn btn--secondary" onclick={() => fileInput.click()}><Icon name="image" size="icon--sm" />Ganti foto</button>
        <button type="button" class="btn btn--secondary" onclick={removePhoto}><Icon name="trash" size="icon--sm" />Hapus foto</button>
      {:else}
        <button type="button" class="btn btn--secondary" onclick={() => cameraInput.click()}><Icon name="camera" size="icon--sm" />Ambil foto</button>
        <button type="button" class="btn btn--secondary" onclick={() => fileInput.click()}><Icon name="image" size="icon--sm" />Pilih dari galeri</button>
      {/if}
    </div>
    <input bind:this={cameraInput} class="visually-hidden" type="file" accept="image/*" capture="environment" aria-label="Ambil foto profil dengan kamera" onchange={onPhoto} />
    <input bind:this={fileInput} class="visually-hidden" type="file" accept="image/*" aria-label="Pilih foto profil dari galeri" onchange={onPhoto} />
    {#if photoError}<span class="err" role="alert"><Icon name="alert" size="icon--sm" />{photoError}</span>{/if}
    {#if photo}<span class="hint">Foto baru siap — ketuk Simpan di bawah untuk menyimpannya.</span>{/if}
  </div>

  <div class="field">
    <label class="field__label" for="pf-name">Nama</label>
    <input id="pf-name" class="input" bind:value={name} maxlength="40" autocomplete="off" placeholder="Nama panggilanmu" />
    <span class="hint">Nama ini dipakai pada sapaan di Beranda.</span>
  </div>
  <div class="field">
    <label class="field__label" for="pf-motto">Motivasi / visi misi keuangan</label>
    <textarea id="pf-motto" class="input input--area" bind:value={motto} maxlength="160" rows="2"
      placeholder="Misalnya: Menabung untuk masa depan yang tenang"></textarea>
    <span class="hint">Kalimat penyemangatmu sendiri. Tampil di Profil dan ringkas di bawah sapaan Beranda.</span>
  </div>
  <div class="field"><label class="field__label" for="pf-notes">Catatan keuangan</label><textarea id="pf-notes" class="input input--area" bind:value={notes} maxlength="2000" placeholder="Tulis catatan keuangan di sini"></textarea></div>
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  <button type="button" class="btn btn--lg btn--block" aria-busy={saving} onclick={save}>Simpan profil</button>
</main>

<style>
  .profile-head { display: flex; align-items: center; gap: var(--space-16); }
  .profile-photo { width: 84px; height: 84px; flex: none; border-radius: 50%; object-fit: cover;
    border: 3px solid var(--color-accent-soft); background: var(--color-accent-soft); }
  .profile-photo--initial { display: grid; place-items: center; color: var(--color-accent);
    font: 700 2rem / 1 var(--font-sans); }
  .profile-head__text { display: grid; gap: 4px; min-width: 0; }
  .profile-head__text strong { font: 700 var(--fs-lg) / var(--lh-lg) var(--font-sans); overflow-wrap: anywhere; }
  .visually-hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
</style>
