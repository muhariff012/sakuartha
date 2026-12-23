<script>
  import Sheet from '../components/Sheet.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, bump, refreshAccounts, accountById, balanceWarning } from '../lib/state.svelte.js';
  import { closeSheet, openSheet, toast } from '../lib/ui.svelte.js';
  import { todayISO, rp } from '../lib/format.js';

  const lastOk = app.accounts.some((a) => a.id === app.settings.last_account_id);
  let fromId = $state(lastOk ? app.settings.last_account_id : app.accounts[0]?.id);
  let toId = $state(app.accounts.find((a) => a.id !== fromId)?.id);
  let amount = $state(0), date = $state(todayISO()), note = $state('');
  let errors = $state({}), error = $state(''), saving = $state(false);
  const enough = $derived(app.accounts.length >= 2);
  const warning = $derived(balanceWarning(accountById(fromId), amount));

  function swap() { [fromId, toId] = [toId, fromId]; errors.same = ''; }

  async function submit() {
    if (saving) return;
    const e = {};
    if (!(amount > 0)) e.amount = 'Jumlah harus lebih dari 0.';
    if (fromId === toId) e.same = 'Dompet asal dan tujuan tidak boleh sama. Pilih dua dompet yang berbeda.';
    if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) e.date = 'Tanggal tidak valid.';
    errors = e;
    if (Object.keys(e).length) return;
    saving = true; error = '';
    try {
      await api.addTransfer({ from_account_id: fromId, to_account_id: toId, amount, occurred_on: date, note: note.trim() || null });
      await refreshAccounts(); bump(); closeSheet();
      toast(`Transfer ${rp(amount)} dari ${accountById(fromId)?.name ?? 'dompet'} ke ${accountById(toId)?.name ?? 'dompet'} tercatat.`);
    } catch (err) { error = friendly(err); } finally { saving = false; }
  }
</script>

<Sheet title="Transfer antar dompet">
  <p class="hint">Transfer hanya <strong>memindahkan uang</strong> dari satu dompet ke dompet lain, misalnya dari bank ke tunai. Ini <strong>bukan pemasukan dan bukan pengeluaran</strong>, jadi kuota Kebutuhan/Keinginan/Tabungan tidak berubah — total uangmu tetap sama, hanya tempatnya berpindah.</p>
  {#if !enough}
    <Banner kind="info" title="Butuh dua dompet">Transfer memerlukan minimal dua dompet. Tambah dompet kedua dulu, lalu kembali ke sini.</Banner>
    <button type="button" class="btn btn--secondary btn--block" onclick={() => openSheet('akun')}><Icon name="plus" size="icon--sm" />Tambah dompet</button>
  {:else}
    <div class="two-col">
      <div class="field">
        <label class="field__label" for="transfer-from">Dari dompet</label>
        <div class="select"><select id="transfer-from" class="input" bind:value={fromId} onchange={() => (errors.same = '')}>{#each app.accounts as a (a.id)}<option value={a.id}>{a.name} · saldo {rp(a.balance)}</option>{/each}</select><Icon name="chevron-down" /></div>
      </div>
      <div class="field">
        <label class="field__label" for="transfer-to">Ke dompet</label>
        <div class="select"><select id="transfer-to" class="input" bind:value={toId} onchange={() => (errors.same = '')}>{#each app.accounts as a (a.id)}<option value={a.id}>{a.name} · saldo {rp(a.balance)}</option>{/each}</select><Icon name="chevron-down" /></div>
      </div>
    </div>
    <button type="button" class="btn btn--ghost" onclick={swap}><Icon name="repeat" size="icon--sm" />Tukar asal dan tujuan</button>
    {#if errors.same}<span class="err" role="alert"><Icon name="alert" size="icon--sm" />{errors.same}</span>{/if}
    <AmountInput id="transfer-amount" bind:value={amount} error={errors.amount} autofocus />
    {#if warning}<Banner kind="warning" title="Saldo dompet asal akan negatif">{warning}</Banner>{/if}
    <div class="two-col">
      <div class="field">
        <label class="field__label" for="transfer-date">Tanggal</label>
        <input id="transfer-date" class="input" type="date" bind:value={date} aria-invalid={errors.date ? 'true' : undefined} />
        {#if errors.date}<span class="err"><Icon name="alert" size="icon--sm" />{errors.date}</span>{/if}
      </div>
      <div class="field">
        <label class="field__label" for="transfer-note">Catatan (opsional)</label>
        <input id="transfer-note" class="input" bind:value={note} maxlength="80" autocomplete="off" placeholder="Misalnya: tarik tunai" />
      </div>
    </div>
    {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  {/if}
  {#snippet footer()}<button type="button" class="btn btn--lg btn--block" aria-busy={saving} disabled={!enough} onclick={submit}>Transfer sekarang</button>{/snippet}
</Sheet>
