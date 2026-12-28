<script>
  import Sheet from '../components/Sheet.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, bump, refreshAccounts, accountById, balanceWarning } from '../lib/state.svelte.js';
  import { closeSheet, askConfirm, toast } from '../lib/ui.svelte.js';
  import { thisMonth, monthOf, todayISO, digitsOf, rp, dateShort } from '../lib/format.js';

  let { bill = null } = $props();
  let name = $state(bill?.name ?? ''), amount = $state(bill?.amount ?? 0), day = $state(bill ? String(bill.due_day) : '');
  let errors = $state({}), error = $state(''), saving = $state(false);
  const month = thisMonth();
  const paid = $derived(bill?.last_paid_month === month);
  const paidWithExpense = $derived(paid && bill?.paid_tx_id != null);

  // Formulir tandai lunas: catat pengeluaran Kebutuhan (bawaan) dari dompet terpilih.
  let recordExpense = $state(true), paidOn = $state(todayISO());
  const lastOk = app.accounts.some((a) => a.id === app.settings.last_account_id);
  let payAccountId = $state(bill?.paid_account_id ?? (lastOk ? app.settings.last_account_id : app.accounts[0]?.id));
  const payAccount = $derived(accountById(payAccountId));
  const payWarning = $derived(recordExpense && !paid ? balanceWarning(payAccount, amount) : null);

  async function save() {
    if (saving) return;
    const e = {}, d = Number(day);
    if (!name.trim()) e.name = 'Nama tagihan wajib diisi.';
    if (!(amount > 0)) e.amount = 'Nominal harus lebih dari 0.';
    if (!(d >= 1 && d <= 31)) e.day = 'Isi tanggal 1 sampai 31.';
    errors = e;
    if (Object.keys(e).length) return;
    saving = true; error = '';
    try {
      const body = { name: name.trim(), amount, due_day: d };
      if (bill) await api.updateBill(bill.id, body); else await api.addBill(body);
      bump(); closeSheet(); toast(bill ? 'Tagihan diperbarui.' : 'Tagihan ditambahkan.');
    } catch (err) { error = friendly(err); } finally { saving = false; }
  }

  async function markPaid() {
    error = '';
    if (recordExpense && monthOf(paidOn) !== month) { error = 'Tanggal pembayaran harus di bulan ini agar tercatat sebagai lunas bulan ini.'; return; }
    try {
      await api.setBillPaid(bill.id, month, recordExpense
        ? { record_expense: true, account_id: payAccountId, paid_on: paidOn, amount }
        : { record_expense: false });
      await refreshAccounts(); bump(); closeSheet();
      toast(recordExpense ? `Lunas. Pengeluaran Kebutuhan ${rp(amount)} tercatat dari ${payAccount?.name ?? 'dompet'}.` : 'Ditandai lunas bulan ini (tanpa mencatat pengeluaran).', {
        label: 'Urungkan',
        fn: async () => {
          try { await api.setBillPaid(bill.id, null); await refreshAccounts(); bump(); toast('Tanda lunas dan pengeluarannya dibatalkan.'); }
          catch (err) { toast(friendly(err)); }
        },
      });
    } catch (err) { error = friendly(err); }
  }

  function unmarkPaid() {
    const doUnmark = async () => {
      const before = { paid_on: bill.paid_on, account_id: bill.paid_account_id };
      try {
        await api.setBillPaid(bill.id, null);
        await refreshAccounts(); bump(); closeSheet();
        toast('Tanda lunas dibatalkan.', {
          label: 'Urungkan',
          fn: async () => {
            try {
              await api.setBillPaid(bill.id, month, before.paid_on
                ? { record_expense: true, account_id: before.account_id, paid_on: before.paid_on, amount: bill.amount }
                : { record_expense: false });
              await refreshAccounts(); bump(); toast('Ditandai lunas lagi.');
            } catch (err) { toast(friendly(err)); }
          },
        });
      } catch (err) { error = friendly(err); }
    };
    if (paidWithExpense) {
      askConfirm({
        title: 'Batalkan lunas?',
        text: `Pengeluaran Kebutuhan ${rp(bill.amount)}${bill.paid_on ? ` pada ${dateShort(bill.paid_on)}` : ''} ikut dihapus dan saldo dompet kembali.`,
        confirmLabel: 'Batalkan lunas', danger: true, onconfirm: doUnmark,
      });
    } else doUnmark();
  }

  function remove() {
    askConfirm({
      title: `Hapus tagihan "${bill.name}"?`,
      text: paidWithExpense ? 'Pengeluaran yang sudah tercatat tidak ikut terhapus.' : undefined,
      confirmLabel: 'Hapus', danger: true,
      onconfirm: async () => {
        const snapshot = { ...bill };
        try {
          await api.removeBill(bill.id); bump(); closeSheet();
          toast('Tagihan dihapus.', {
            label: 'Urungkan',
            fn: async () => {
              try {
                const list = await api.addBill({ name: snapshot.name, amount: snapshot.amount, due_day: snapshot.due_day });
                const restored = list[list.length - 1];
                if (snapshot.last_paid_month) {
                  await api.setBillPaid(restored.id, snapshot.last_paid_month,
                    snapshot.paid_tx_id ? { record_expense: false, paid_tx_id: snapshot.paid_tx_id } : { record_expense: false });
                }
                bump(); toast('Tagihan dikembalikan.');
              } catch (err) { toast(friendly(err)); }
            },
          });
        } catch (err) { error = friendly(err); }
      },
    });
  }
</script>

<Sheet title={bill ? 'Ubah tagihan' : 'Tambah tagihan'}>
  <p class="hint">Tagihan adalah pengingat pembayaran berulang. Menandai lunas bisa sekaligus mencatat pengeluarannya.</p>
  <div class="field">
    <label class="field__label" for="bill-name">Nama tagihan</label>
    <input id="bill-name" class="input" bind:value={name} maxlength="60" autocomplete="off" placeholder="Misalnya: Listrik" aria-invalid={errors.name ? 'true' : undefined} />
    {#if errors.name}<span class="err"><Icon name="alert" size="icon--sm" />{errors.name}</span>{/if}
  </div>
  <AmountInput id="bill-amount" bind:value={amount} label="Nominal" error={errors.amount} />
  <div class="field">
    <label class="field__label" for="bill-day">Jatuh tempo setiap tanggal</label>
    <input id="bill-day" class="input" inputmode="numeric" maxlength="2" value={day} oninput={(e) => { day = digitsOf(e.currentTarget.value).slice(0, 2); e.currentTarget.value = day; }} placeholder="1 sampai 31" aria-invalid={errors.day ? 'true' : undefined} />
    {#if errors.day}<span class="err"><Icon name="alert" size="icon--sm" />{errors.day}</span>{/if}
  </div>
  {#if bill}
    {#if paidWithExpense}
      <Banner kind="info" title="Sudah lunas bulan ini">
        Pengeluaran Kebutuhan {rp(bill.amount)}{bill.paid_on ? ` tercatat pada ${dateShort(bill.paid_on)}` : ''}. Tidak akan tercatat dua kali.
      </Banner>
      <button type="button" class="btn btn--secondary btn--block" onclick={unmarkPaid}><Icon name="x" size="icon--sm" />Batalkan lunas</button>
    {:else}
      <section class="card stack-8" aria-label="Tandai lunas">
        <div class="section__title">{paid ? 'Lengkapi tanda lunas' : 'Tandai lunas bulan ini'}</div>
        {#if paid}<p class="hint">Tagihan ini sudah ditandai lunas, tapi pengeluarannya belum tercatat. Lengkapi sekarang agar saldo dan kuota Kebutuhan ikut berubah.</p>{/if}
        <label class="setting row--static" for="bill-record">
          <span class="setting__text">
            <span class="setting__title">Catat sebagai pengeluaran Kebutuhan</span>
            <span class="setting__desc">Mengurangi saldo dompet dan kuota Kebutuhan sebesar {rp(amount)}.</span>
          </span>
          <input id="bill-record" class="switch" type="checkbox" bind:checked={recordExpense} />
        </label>
        {#if recordExpense}
          <div class="two-col">
            <div class="field">
              <label class="field__label" for="bill-pay-acct">Dibayar dari dompet</label>
              <div class="select"><select id="bill-pay-acct" class="input" bind:value={payAccountId}>{#each app.accounts as a (a.id)}<option value={a.id}>{a.name} · saldo {rp(a.balance)}</option>{/each}</select><Icon name="chevron-down" /></div>
            </div>
            <div class="field"><label class="field__label" for="bill-pay-date">Tanggal bayar</label><input id="bill-pay-date" class="input" type="date" bind:value={paidOn} /></div>
          </div>
          {#if payWarning}<Banner kind="warning" title="Saldo akan negatif">{payWarning}</Banner>{/if}
        {/if}
        <button type="button" class="btn btn--secondary btn--block" onclick={markPaid}><Icon name="check" size="icon--sm" />{paid ? 'Catat pengeluaran & lunas' : 'Tandai lunas'}</button>
        {#if paid}<button type="button" class="btn btn--ghost btn--block" onclick={unmarkPaid}>Batalkan tanda lunas</button>{/if}
      </section>
    {/if}
    <button type="button" class="btn btn--ghost" onclick={remove}><Icon name="trash" size="icon--sm" />Hapus tagihan</button>
  {/if}
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  {#snippet footer()}<button type="button" class="btn btn--lg btn--block" aria-busy={saving} onclick={save}>{bill ? 'Simpan tagihan' : 'Tambah tagihan'}</button>{/snippet}
</Sheet>
