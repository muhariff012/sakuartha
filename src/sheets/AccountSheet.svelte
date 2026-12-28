<script>
  import Sheet from '../components/Sheet.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, bump, refreshAccounts } from '../lib/state.svelte.js';
  import { closeSheet, askConfirm, toast } from '../lib/ui.svelte.js';
  import { ACCOUNT_KINDS } from '../lib/meta.js';
  import { rp } from '../lib/format.js';

  let { account = null } = $props();
  let kind = $state(account?.kind ?? 'bank'), name = $state(account?.name ?? ''), opening = $state(account?.opening_balance ?? 0);
  let error = $state(''), nameError = $state(''), saving = $state(false);
  const openingChanged = $derived(account && opening !== account.opening_balance);

  async function save() {
    if (saving) return;
    nameError = name.trim() ? '' : 'Nama dompet wajib diisi.';
    if (nameError) return;
    saving = true; error = '';
    try {
      const body = { name: name.trim(), kind, opening_balance: opening };
      app.accounts = account ? await api.updateAccount(account.id, body) : await api.addAccount(body);
      await refreshAccounts(); bump(); closeSheet(); toast(account ? 'Dompet diperbarui.' : 'Dompet ditambahkan.');
    } catch (e) { error = friendly(e); } finally { saving = false; }
  }
  function archive() {
    askConfirm({
      title: `Sembunyikan dompet "${account.name}"?`,
      text: 'Dompet tidak muncul lagi di pilihan, tetapi riwayat transaksi dan setorannya tetap utuh. Kamu bisa menampilkannya lagi kapan pun di menu Dompet.',
      confirmLabel: 'Sembunyikan', danger: true,
      onconfirm: async () => {
        try {
          app.accounts = await api.archiveAccount(account.id);
          await refreshAccounts(); bump(); closeSheet();
          toast('Dompet disembunyikan.', {
            label: 'Urungkan',
            fn: async () => {
              try { app.accounts = await api.restoreAccount(account.id); await refreshAccounts(); bump(); toast('Dompet ditampilkan lagi.'); }
              catch (e) { toast(friendly(e)); }
            },
          });
        } catch (e) { error = friendly(e); }
      },
    });
  }
</script>

<Sheet title={account ? 'Ubah dompet' : 'Tambah dompet'}>
  <div class="field">
    <span class="field__label" id="acc-kind">Jenis dompet</span>
    <div class="chips" role="group" aria-labelledby="acc-kind">
      {#each ACCOUNT_KINDS as k (k.value)}<button type="button" class="chip" aria-pressed={kind === k.value} onclick={() => (kind = k.value)}><Icon name={k.icon} size="icon--sm" />{k.label}</button>{/each}
    </div>
  </div>
  <div class="field">
    <label class="field__label" for="acc-name">Nama dompet</label>
    <input id="acc-name" class="input" bind:value={name} maxlength="60" autocomplete="off" placeholder="Misalnya: Rekening harian" aria-invalid={nameError ? 'true' : undefined} />
    {#if nameError}<span class="err"><Icon name="alert" size="icon--sm" />{nameError}</span>{/if}
  </div>
  <AmountInput id="acc-open" bind:value={opening} label="Saldo awal" />
  <p class="hint">Saldo awal adalah uang yang sudah ada di dompet ini saat kamu mulai mencatat. Ia bukan pemasukan, jadi tidak masuk kuota. Saldo dompet sekarang = saldo awal + pemasukan − pengeluaran − setoran tujuan.</p>
  {#if openingChanged}
    <Banner kind="warning" title="Saldo dompet ikut berubah">
      Mengubah saldo awal dari {rp(account.opening_balance)} menjadi {rp(opening)} langsung mengubah saldo {account.name} sebesar {rp(Math.abs(opening - account.opening_balance))}, tanpa transaksi baru. Lakukan hanya untuk mengoreksi saldo awal, bukan mencatat pemasukan.
    </Banner>
  {/if}
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  {#if account}<button type="button" class="btn btn--ghost" onclick={archive}><Icon name="eye-off" size="icon--sm" />Sembunyikan dompet</button>{/if}
  {#snippet footer()}<button type="button" class="btn btn--lg btn--block" aria-busy={saving} onclick={save}>{account ? 'Simpan dompet' : 'Tambah dompet'}</button>{/snippet}
</Sheet>
