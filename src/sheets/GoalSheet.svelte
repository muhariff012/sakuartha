<script>
  import Sheet from '../components/Sheet.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import Banner from '../components/Banner.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, bump, refreshAccounts, accountById, balanceWarning } from '../lib/state.svelte.js';
  import { closeSheet, askConfirm, toast } from '../lib/ui.svelte.js';
  import { rp, todayISO, dateShort } from '../lib/format.js';

  let { goal = null, depositDate = null } = $props();
  let name = $state(goal?.name ?? ''), target = $state(goal?.target_amount ?? 0), due = $state(goal?.target_date ?? '');
  let error = $state(''), errors = $state({}), saving = $state(false);
  let dep = $state(0), depDate = $state(depositDate ?? todayISO()), depError = $state(''), saved = $state(goal?.saved ?? 0), contribs = $state([]);
  const lastOk = app.accounts.some((a) => a.id === app.settings.last_account_id);
  let depAccountId = $state(lastOk ? app.settings.last_account_id : app.accounts[0]?.id);
  const depAccount = $derived(accountById(depAccountId));
  const depWarning = $derived(balanceWarning(depAccount, dep));

  async function loadContribs() { if (goal) contribs = await api.listContributions(goal.id); }
  $effect(() => { loadContribs().catch(() => {}); });
  function sync(list) { const g = list.find((x) => x.id === goal.id); if (g) saved = g.saved; }

  async function save() {
    if (saving) return;
    const e = {};
    if (!name.trim()) e.name = 'Nama tujuan wajib diisi.';
    if (!(target > 0)) e.target = 'Target harus lebih dari 0.';
    errors = e;
    if (Object.keys(e).length) return;
    saving = true; error = '';
    try {
      const body = { name: name.trim(), target_amount: target, target_date: due || null };
      if (goal) await api.updateGoal(goal.id, body); else await api.addGoal(body);
      bump(); closeSheet(); toast(goal ? 'Tujuan diperbarui.' : 'Tujuan ditambahkan. Ketuk tujuan untuk menyetor.');
    } catch (err) { error = friendly(err); } finally { saving = false; }
  }
  async function deposit() {
    depError = '';
    if (!(dep > 0)) { depError = 'Setoran harus lebih dari 0.'; return; }
    if (!depAccountId) { depError = 'Pilih dompet sumber setoran.'; return; }
    try {
      sync(await api.addContribution({ goal_id: goal.id, amount: dep, contributed_on: depDate, note: null, account_id: depAccountId }));
      const amount = dep; dep = 0;
      await refreshAccounts(); bump(); await loadContribs();
      toast(`Setoran ${rp(amount)} dari ${depAccount?.name ?? 'dompet'} dicatat. Kuota Tabungan bertambah.`);
    } catch (err) { depError = friendly(err); }
  }
  async function undeposit(c) {
    try {
      sync(await api.deleteContribution(c.id));
      await refreshAccounts(); bump(); await loadContribs();
      toast('Setoran dihapus.', {
        label: 'Urungkan',
        fn: async () => {
          try {
            sync(await api.addContribution({ goal_id: goal.id, amount: c.amount, contributed_on: c.contributed_on, note: c.note, account_id: c.account_id }));
            await refreshAccounts(); bump(); await loadContribs(); toast('Setoran dikembalikan.');
          } catch (err) { toast(friendly(err)); }
        },
      });
    } catch (err) { depError = friendly(err); }
  }
  function remove() {
    askConfirm({
      title: `Hapus tujuan "${goal.name}"?`,
      text: `Semua setoran untuk tujuan ini ikut terhapus dan uangnya kembali ke dompet sumber masing-masing. Kamu masih bisa mengurungkannya sesaat setelah menghapus.`,
      confirmLabel: 'Hapus', danger: true,
      onconfirm: async () => {
        const snapshot = { name: goal.name, target_amount: goal.target_amount, target_date: goal.target_date, contribs: [...contribs] };
        try {
          await api.removeGoal(goal.id, 'delete');
          await refreshAccounts(); bump(); closeSheet();
          toast('Tujuan dihapus.', {
            label: 'Urungkan',
            fn: async () => {
              try {
                const list = await api.addGoal({ name: snapshot.name, target_amount: snapshot.target_amount, target_date: snapshot.target_date });
                const restored = list[list.length - 1];
                for (const c of [...snapshot.contribs].reverse()) {
                  await api.addContribution({ goal_id: restored.id, amount: c.amount, contributed_on: c.contributed_on, note: c.note, account_id: c.account_id });
                }
                await refreshAccounts(); bump(); toast('Tujuan dikembalikan.');
              } catch (err) { toast(friendly(err)); }
            },
          });
        } catch (err) { error = friendly(err); }
      },
    });
  }
</script>

<Sheet title={goal ? 'Ubah tujuan' : 'Tambah tujuan'}>
  <p class="hint">Tujuan adalah tempat menyisihkan uang (misalnya liburan atau dana darurat). Setoran ke tujuan mengisi kuota Tabungan di Beranda.</p>
  <div class="field">
    <label class="field__label" for="goal-name">Nama tujuan</label>
    <input id="goal-name" class="input" bind:value={name} maxlength="60" autocomplete="off" placeholder="Misalnya: Liburan" aria-invalid={errors.name ? 'true' : undefined} />
    {#if errors.name}<span class="err"><Icon name="alert" size="icon--sm" />{errors.name}</span>{/if}
  </div>
  <AmountInput id="goal-target" bind:value={target} label="Target" error={errors.target} />
  <div class="field"><label class="field__label" for="goal-due">Tenggat (opsional)</label><input id="goal-due" class="input" type="date" bind:value={due} /></div>

  {#if goal}
    <section class="card stack-8" aria-label="Setoran tujuan">
      <div class="section__title">Setor ke tujuan ini</div>
      <p class="hint">Terkumpul {rp(saved)} dari {rp(goal.target_amount)}. Setoran mengurangi saldo dompet sumber dan mengisi kuota Tabungan bulan tanggal setoran — bukan pengeluaran, jadi kuota Kebutuhan/Keinginan tidak berkurang.</p>
      <div class="two-col">
        <AmountInput id="goal-dep" bind:value={dep} label="Nominal setoran" error={depError} />
        <div class="field"><label class="field__label" for="goal-dep-date">Tanggal setoran</label><input id="goal-dep-date" class="input" type="date" bind:value={depDate} /></div>
      </div>
      <div class="field">
        <label class="field__label" for="goal-dep-acct">Diambil dari dompet</label>
        <div class="select"><select id="goal-dep-acct" class="input" bind:value={depAccountId}>{#each app.accounts as a (a.id)}<option value={a.id}>{a.name} · saldo {rp(a.balance)}</option>{/each}</select><Icon name="chevron-down" /></div>
      </div>
      {#if depWarning}<Banner kind="warning" title="Saldo akan negatif">{depWarning}</Banner>{/if}
      <button type="button" class="btn btn--secondary btn--block" onclick={deposit}><Icon name="piggy" size="icon--sm" />Setor dari {depAccount?.name ?? 'dompet'}</button>
    </section>
    {#if contribs.length}
      <div class="stack-8">
        <div class="section__title">Setoran terakhir</div>
        <div class="list">
          {#each contribs.slice(0, 6) as c (c.id)}
            <div class="setting row--static">
              <span class="setting__text">
                <span class="setting__title">{rp(c.amount)}</span>
                <span class="setting__desc">{dateShort(c.contributed_on)} · {c.account_name ? `dari ${c.account_name}` : 'setoran lama, tanpa dompet (saldo tidak berubah)'}</span>
              </span>
              <button type="button" class="btn btn--icon" aria-label="Hapus setoran {rp(c.amount)}" onclick={() => undeposit(c)}><Icon name="trash" /></button>
            </div>
          {/each}
        </div>
      </div>
    {/if}
    <button type="button" class="btn btn--ghost" onclick={remove}><Icon name="trash" size="icon--sm" />Hapus tujuan</button>
  {/if}
  {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
  {#snippet footer()}<button type="button" class="btn btn--lg btn--block" aria-busy={saving} onclick={save}>{goal ? 'Simpan tujuan' : 'Tambah tujuan'}</button>{/snippet}
</Sheet>
