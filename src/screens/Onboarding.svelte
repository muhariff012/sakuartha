<script>
  import RatioEditor from '../components/RatioEditor.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import DompetArt from '../components/DompetArt.svelte';
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app, load } from '../lib/state.svelte.js';
  import { replace } from '../lib/router.svelte.js';
  import { BUCKETS, ACCOUNT_KINDS } from '../lib/meta.js';
  import { rp } from '../lib/format.js';

  // Langkah: 1 sambutan, 2 nama, 3 konsep 50/30/20 + contoh, 4 rasio, 5 dompet+saldo awal, 6 ringkasan.
  const STEPS = 6;
  let step = $state(1), name = $state(''), ratio = $state({ need: 50, want: 30, save: 20 }), error = $state(''), saving = $state(false);
  const firstWallet = app.accounts[0] ?? null;
  let walletName = $state(firstWallet?.name ?? 'Tunai'), walletKind = $state(firstWallet?.kind ?? 'cash'), opening = $state(firstWallet?.opening_balance ?? 0);
  const total = $derived(ratio.need + ratio.want + ratio.save);
  const titles = { 2: 'Siapa namamu?', 3: 'Cara membagi uang', 4: 'Atur anggaran', 5: 'Dompet pertamamu', 6: 'Siap mulai' };
  const example = 5_000_000;

  async function finish() {
    saving = true; error = '';
    try {
      await api.setSetting('user_name', name);
      await api.setRatio(ratio.need, ratio.want, ratio.save);
      const wallet = { name: walletName.trim() || 'Tunai', kind: walletKind, opening_balance: opening };
      if (firstWallet) await api.updateAccount(firstWallet.id, wallet); else await api.addAccount(wallet);
      await api.setSetting('onboarding_done', '1');
      await load(); replace('/beranda');
    } catch (e) { error = friendly(e); } finally { saving = false; }
  }
  const benefits = [['income', 'Catat pemasukan dan pengeluaran dalam hitungan detik'], ['percent', 'Bagi pendapatan jadi Kebutuhan, Keinginan, Tabungan'], ['download', 'Cadangkan data kapan saja ke berkas milikmu']];
</script>

{#if step > 1}
  <header class="app-bar app-bar--back">
    <button type="button" class="btn btn--icon" aria-label="Kembali" onclick={() => (step -= 1)}><Icon name="chevron-left" /></button>
    <h1 class="app-bar__title">{titles[step]}</h1>
  </header>
{/if}
<main class="screen stack" class:screen--top={step === 1}>
  {#if step > 1}
    <div class="stack-8"><div class="steps" role="img" aria-label="Langkah {step} dari {STEPS}">{#each Array.from({ length: STEPS }, (_, i) => i + 1) as n (n)}<span class:is-done={n <= step}></span>{/each}</div><span class="t-xs muted">Langkah {step} dari {STEPS}</span></div>
  {/if}
  {#if step === 1}
    <div class="stack-8"><DompetArt class="ob-art" /><h1 class="t-xl">SakuArtha</h1><p class="muted">Pencatat keuangan pribadi yang bekerja tanpa internet. Semua data tersimpan di perangkat ini dan tidak dikirim ke mana pun.</p></div>
    <div class="list">{#each benefits as [icon, text] (text)}<div class="setting row--static"><span class="setting__icon"><Icon name={icon} /></span><span class="setting__text"><span class="setting__title">{text}</span></span></div>{/each}</div>
    <button type="button" class="btn btn--lg btn--block" onclick={() => (step = 2)} data-testid="ob-start">Mulai</button>
  {:else if step === 2}
    <div class="stack-8"><h2 class="t-xl">Siapa namamu?</h2><p class="muted">Dipakai untuk menyapa. Boleh dikosongkan.</p></div>
    <div class="field"><label class="field__label" for="ob-name">Nama panggilan</label><input id="ob-name" class="input" bind:value={name} maxlength="40" autocomplete="off" /></div>
    <button type="button" class="btn btn--lg btn--block" onclick={() => (step = 3)} data-testid="ob-next-name">Lanjut</button>
  {:else if step === 3}
    <div class="stack-8">
      <h2 class="t-xl">Bagi pendapatan jadi tiga</h2>
      <p class="muted">SakuArtha memakai aturan <strong>50/30/20</strong>: dari setiap pemasukan, separuhnya untuk kebutuhan, sebagian untuk keinginan, dan sisanya disisihkan sebagai tabungan. Ini panduan, bukan larangan — rasionya bisa kamu ubah.</p>
    </div>
    <div class="list">
      {#each Object.entries(BUCKETS) as [key, b] (key)}
        <div class="setting row--static">
          <span class="setting__icon"><Icon name={b.icon} /></span>
          <span class="setting__text">
            <span class="setting__title">{b.label} · {key === 'need' ? 50 : key === 'want' ? 30 : 20}%</span>
            <span class="setting__desc">{b.desc} Contoh: {b.examples}</span>
          </span>
        </div>
      {/each}
    </div>
    <p class="hint">Contoh pemasukan {rp(example)} sebulan: Kebutuhan {rp(example * 50 / 100)}, Keinginan {rp(example * 30 / 100)}, Tabungan {rp(example * 20 / 100)}. Kuota Tabungan terisi saat kamu menyetor ke tujuan di menu Rencana.</p>
    <button type="button" class="btn btn--lg btn--block" onclick={() => (step = 4)} data-testid="ob-next-concept">Paham, lanjut</button>
  {:else if step === 4}
    <div class="stack-8"><h2 class="t-xl">Atur rasionya</h2><p class="muted">Tentukan persen untuk Kebutuhan, Keinginan, dan Tabungan. Totalnya harus 100%. Bawaan 50/30/20 cocok untuk kebanyakan orang.</p></div>
    <RatioEditor bind:ratio />
    <button type="button" class="btn btn--lg btn--block" disabled={total !== 100} onclick={() => (step = 5)} data-testid="ob-next-ratio">Lanjut</button>
  {:else if step === 5}
    <div class="stack-8">
      <h2 class="t-xl">Dompet pertamamu</h2>
      <p class="muted">Dompet adalah tempat uangmu berada. Isi saldo yang sudah ada sekarang sebagai <strong>saldo awal</strong> — itu bukan pemasukan, jadi tidak masuk kuota. Tanpa saldo awal, pengeluaran pertama akan membuat saldo negatif dan aplikasi akan memperingatkanmu.</p>
    </div>
    <div class="field">
      <span class="field__label" id="ob-wallet-kind">Jenis dompet</span>
      <div class="chips" role="group" aria-labelledby="ob-wallet-kind">
        {#each ACCOUNT_KINDS as k (k.value)}<button type="button" class="chip" aria-pressed={walletKind === k.value} onclick={() => (walletKind = k.value)}><Icon name={k.icon} size="icon--sm" />{k.label}</button>{/each}
      </div>
    </div>
    <div class="field"><label class="field__label" for="ob-wallet-name">Nama dompet</label><input id="ob-wallet-name" class="input" bind:value={walletName} maxlength="60" autocomplete="off" placeholder="Misalnya: Tunai" /></div>
    <AmountInput id="ob-opening" bind:value={opening} label="Saldo awal (uang yang sudah ada)" />
    <p class="hint">Dompet lain (bank, e-wallet) bisa ditambah nanti di Lainnya → Dompet.</p>
    <button type="button" class="btn btn--lg btn--block" onclick={() => (step = 6)} data-testid="ob-next-wallet">Lanjut</button>
  {:else}
    <div class="stack-8"><h2 class="t-xl">{name ? `Siap, ${name}` : 'Siap mulai'}</h2><p class="muted">Semua ini bisa diubah nanti di Pengaturan dan Dompet.</p></div>
    <div class="list">
      <div class="setting row--static"><span class="setting__text"><span class="setting__desc">Nama</span><span class="setting__title">{name || 'Belum diisi'}</span></span></div>
      <div class="setting row--static"><span class="setting__text"><span class="setting__desc">Rasio Kebutuhan/Keinginan/Tabungan</span><span class="setting__title">{ratio.need}/{ratio.want}/{ratio.save}</span></span></div>
      <div class="setting row--static"><span class="setting__text"><span class="setting__desc">Dompet pertama</span><span class="setting__title">{walletName.trim() || 'Tunai'} · saldo awal {rp(opening)}</span></span></div>
    </div>
    <p class="hint">Ingat membuat cadangan berkala dari menu Lainnya. Tanpa internet, cadangan adalah satu-satunya salinan datamu. Penjelasan konsep selalu ada di Lainnya → Bantuan &amp; konsep.</p>
    {#if error}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{error}</div>{/if}
    <button type="button" class="btn btn--lg btn--block" aria-busy={saving} onclick={finish} data-testid="ob-finish">Mulai mencatat</button>
  {/if}
</main>

<style>
  :global(.ob-art) { width: min(62vw, 220px); }
</style>
