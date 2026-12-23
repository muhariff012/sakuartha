<script>
  import AppBar from '../components/AppBar.svelte';
  import Segmented from '../components/Segmented.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import { rp } from '../lib/format.js';

  let tab = $state('biasa');
  let cur = $state('0'), acc = $state(null), op = $state(null), fresh = $state(true), err = $state('');
  const round = (n) => Math.round(n * 1e8) / 1e8;
  const OPS = { '+': (a, b) => a + b, '−': (a, b) => a - b, '×': (a, b) => a * b, '÷': (a, b) => (b === 0 ? null : a / b) };
  const intFmt = new Intl.NumberFormat('id-ID');
  const show = (s) => { const [i, f] = s.split('.'); return (i.startsWith('-') ? '-' : '') + intFmt.format(Math.abs(Number(i))) + (f !== undefined ? ',' + f : ''); };
  function clear() { cur = '0'; acc = null; op = null; fresh = true; err = ''; }
  function digit(d) { err = ''; if (fresh) { cur = d; fresh = false; } else if (cur.replace(/[-.]/g, '').length < 15) cur = cur === '0' ? d : cur + d; }
  function dot() { if (fresh) { cur = '0.'; fresh = false; } else if (!cur.includes('.')) cur += '.'; }
  function back() { if (!fresh && cur.length > 1) cur = cur.slice(0, -1); else cur = '0'; }
  function percent() { cur = String(round(Number(cur) / 100)); fresh = true; }
  function compute() { const r = OPS[op](acc, Number(cur)); if (r === null) { clear(); err = 'Tidak bisa dibagi nol'; return false; } acc = round(r); cur = String(acc); return true; }
  function operate(o) { err = ''; if (op && !fresh) { if (!compute()) return; } else acc = Number(cur); op = o; fresh = true; }
  function equals() { if (op && acc !== null && compute()) { op = null; fresh = true; } }
  const keys = [['C', 'clr'], ['⌫', 'back'], ['%', 'op'], ['÷', 'op'], ['7'], ['8'], ['9'], ['×', 'op'], ['4'], ['5'], ['6'], ['−', 'op'], ['1'], ['2'], ['3'], ['+', 'op'], ['0', 'wide'], [','], ['=', 'eq']];
  function press(k) {
    if (/^\d$/.test(k)) digit(k); else if (k === ',') dot(); else if (k === 'C') clear(); else if (k === '⌫') back();
    else if (k === '%') percent(); else if (k === '=') equals(); else operate(k);
  }

  // Dana darurat: perkiraan umum 3 sampai 12 kali pengeluaran bulanan; bukan nasihat keuangan.
  const STATUSES = [{ value: 'single_aman', label: 'Single (aman)', months: 3 }, { value: 'single', label: 'Single', months: 6 }, { value: 'menikah', label: 'Menikah', months: 9 }, { value: 'anak1', label: '1 Anak', months: 12 }, { value: 'anak2', label: '2+ Anak', months: 12 }];
  let monthly = $state(0), status = $state('single');
  const sel = $derived(STATUSES.find((s) => s.value === status));
</script>

<AppBar title="Kalkulator" back="/lainnya" />
<main class="screen stack">
  <Segmented label="Alat" bind:value={tab} options={[{ value: 'biasa', label: 'Biasa' }, { value: 'darurat', label: 'Dana darurat' }]} />
  {#if tab === 'biasa'}
    <div class="calc__display" role="status" aria-label="Hasil" data-testid="calc-display">{err || show(cur)}</div>
    <div class="calc__grid">
      {#each keys as [k, kind] (k)}
        <button type="button" class="calc__key" class:calc__key--op={kind === 'op'} class:calc__key--eq={kind === 'eq'} class:calc__key--clr={kind === 'clr'} class:calc__key--wide={kind === 'wide'} aria-label={k === '⌫' ? 'Hapus satu angka' : undefined} onclick={() => press(k)}>
          {#if k === '⌫'}<Icon name="backspace" />{:else}{k}{/if}
        </button>
      {/each}
    </div>
  {:else}
    <div class="card stack">
      <AmountInput id="em-monthly" bind:value={monthly} label="Pengeluaran per bulan" />
      <div class="field"><span class="field__label" id="em-status">Status dan tanggungan</span>
        <div class="chips" role="group" aria-labelledby="em-status">{#each STATUSES as s (s.value)}<button type="button" class="chip" aria-pressed={status === s.value} onclick={() => (status = s.value)}>{#if status === s.value}<Icon name="check" size="icon--sm" />{/if}{s.label}</button>{/each}</div></div>
    </div>
    <section class="card hero" aria-live="polite"><div class="hero__label"><span>Dana darurat ideal ({sel.months} bulan pengeluaran)</span></div><div class="hero__amount" data-testid="em-result">{rp(monthly * sel.months)}</div></section>
    <p class="hint">Perkiraan umum: 3 sampai 12 kali pengeluaran bulanan, tergantung tanggungan. Bukan nasihat keuangan.</p>
  {/if}
</main>
