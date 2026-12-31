<script>
  // Scan struk OCR offline + form edit sebelum simpan (Jalur C).
  // Komponen ini TIDAK menyimpan sendiri: tombol Simpan memanggil onSave(tx)
  // milik koordinator. Gambar tidak pernah meninggalkan perangkat.
  //
  // API (props):
  //   accounts         [{id, name}] daftar dompet untuk pilihan "Dibayar dari"
  //   defaultAccountId id dompet terpilih awal (opsional)
  //   defaultBucket    'need' | 'want' | null (opsional)
  //   onSave           async (tx) => void | false
  //                    tx = { kind:'expense', amount, name, bucket, account_id,
  //                           occurred_on, itemsText, receipt:{...}, photo (data URL bukti struk|null) }
  //                    Lempar Error untuk menampilkan pesan & tetap membuka form;
  //                    kembalikan false bila koordinator menutup sheet sendiri.
  //   onClose          opsional; bawaan closeSheet() dari lib/ui.svelte.js
  //
  // Keputusan UI (skill ui-ux-pro-max, domain ux): indikator langkah +
  // progres determinate ber-aria-live, target sentuh >=48px & jarak >=8px,
  // seret-jatuh tidak pernah jadi satu-satunya cara (tombol selalu ada),
  // label terlihat untuk semua isian, error di dekat field + ringkasan error
  // yang bisa difokus, isian pengguna tidak hilang saat OCR/simpan gagal,
  // teks mentah OCR di balik <details> (progressive disclosure).
  import { untrack } from 'svelte';
  import Sheet from '../components/Sheet.svelte';
  import AmountInput from '../components/AmountInput.svelte';
  import Icon from '../components/Icon.svelte';
  import { BUCKETS } from '../lib/meta.js';
  import { todayISO, rp } from '../lib/format.js';
  import { closeSheet } from '../lib/ui.svelte.js';
  import { parseReceipt, validateReceiptFile, formatItemsSummary } from '../lib/receiptParser.js';
  import { recognizeReceipt } from '../lib/receiptOcr.js';
  import { compressPhoto } from '../lib/photo.js';

  let { accounts = [], defaultAccountId = null, defaultBucket = null, onSave, onClose = null } = $props();

  let phase = $state('pick'); // 'pick' | 'ocr' | 'form'
  const step = $derived(phase === 'pick' ? 1 : phase === 'ocr' ? 2 : 3);

  let previewUrl = $state('');
  let fileName = $state('');
  let pickError = $state('');
  let dragging = $state(false);
  let progress = $state({ label: '', percent: 0 });
  let notice = $state(null); // {kind:'ok'|'warn', text}
  let parsed = $state(null);
  let confidence = $state(null);
  // Bukti struk: foto hasil scan diperkecil (maks 900px JPEG) dan ikut tersimpan
  // sebagai foto lampiran transaksi (masuk cadangan), kecuali pengguna melepas centangnya.
  let receiptPhoto = $state(null), keepPhoto = $state(true), photoNote = $state('');

  // Isian form (selalu bisa diedit; OCR hanya mengisi tebakan awal).
  let amount = $state(0);
  let name = $state('');
  let date = $state(todayISO());
  let bucket = $state(untrack(() => defaultBucket));
  let accountId = $state(untrack(() =>
    accounts.some((a) => a.id === defaultAccountId) ? defaultAccountId : (accounts[0]?.id ?? null),
  ));
  let itemsText = $state('');
  let errors = $state({});
  let formError = $state('');
  let saving = $state(false);

  let cameraInput = $state(), fileInput = $state(), errorSummary = $state(), formHeading = $state();
  let aborter = null;
  let runSeq = 0;

  function setPreview(file) {
    if (previewUrl) URL.revokeObjectURL(previewUrl);
    previewUrl = file ? URL.createObjectURL(file) : '';
    fileName = file?.name || '';
  }
  $effect(() => () => { if (previewUrl) URL.revokeObjectURL(previewUrl); aborter?.abort(); });

  async function handleFile(file) {
    if (!file) return;
    const check = validateReceiptFile(file);
    if (!check.ok) { pickError = check.error; return; }
    pickError = '';
    receiptPhoto = null; keepPhoto = true; photoNote = '';
    // Kompres bukti struk sambil OCR berjalan; gagal kompres tidak menghalangi pencatatan.
    compressPhoto(file).then((photo) => { receiptPhoto = photo; })
      .catch(() => { photoNote = 'Foto bukti tidak bisa diperkecil, jadi transaksi akan disimpan tanpa foto. Isian hasil scan tetap bisa disimpan.'; });
    setPreview(file);
    phase = 'ocr';
    progress = { label: 'Menyiapkan gambar…', percent: 2 };
    aborter = new AbortController();
    const seq = ++runSeq;
    try {
      const { text, confidence: conf } = await recognizeReceipt(file, {
        signal: aborter.signal,
        onProgress: (p) => { if (seq === runSeq) progress = p; },
      });
      if (seq !== runSeq) return;
      confidence = Math.round(conf);
      parsed = parseReceipt(text);
      if (parsed.total) amount = parsed.total;
      if (parsed.store) name = parsed.store;
      if (parsed.date) date = parsed.date;
      itemsText = formatItemsSummary(parsed.items);
      notice = !text.trim()
        ? { kind: 'warn', text: 'Tidak ada teks yang terbaca dari foto ini. Isi form di bawah secara manual, atau coba foto yang lebih terang dan tajam.' }
        : !parsed.total
          ? { kind: 'warn', text: 'Teks terbaca, tetapi total belanja tidak ditemukan. Periksa foto dan isi nominal secara manual.' }
          : { kind: 'ok', text: `Struk terbaca (keyakinan OCR ${confidence}%). Periksa dan betulkan bila ada yang keliru sebelum menyimpan.` };
    } catch (e) {
      if (seq !== runSeq) return;
      // OCR gagal/dibatalkan: form manual tetap muncul dengan pratinjau.
      confidence = null;
      parsed = null;
      notice = { kind: 'warn', text: `${e.message} Isi form di bawah secara manual.` };
    }
    phase = 'form';
    queueMicrotask(() => formHeading?.focus());
  }

  function cancelOcr() { aborter?.abort(); }

  function onDrop(e) {
    e.preventDefault();
    dragging = false;
    handleFile(e.dataTransfer?.files?.[0]);
  }

  function validate() {
    const e = {};
    if (!(amount > 0)) e.amount = 'Jumlah harus lebih dari 0.';
    if (!bucket) e.bucket = 'Pilih Kebutuhan atau Keinginan.';
    if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) e.date = 'Tanggal tidak valid.';
    if (accounts.length && !accountId) e.account = 'Pilih dompet.';
    errors = e;
    if (Object.keys(e).length) queueMicrotask(() => errorSummary?.focus());
    return Object.keys(e).length === 0;
  }

  async function submit() {
    if (saving || !validate()) return;
    saving = true;
    formError = '';
    const tx = {
      kind: 'expense',
      amount,
      name: name.trim() || null,
      bucket,
      account_id: accountId,
      occurred_on: date,
      itemsText: itemsText.trim(),
      receipt: parsed ? { ...$state.snapshot(parsed), confidence } : null,
      photo: keepPhoto ? receiptPhoto : null,
    };
    try {
      const result = await onSave?.(tx);
      if (result !== false) (onClose ?? closeSheet)();
    } catch (e) {
      // Isian tetap utuh supaya pengguna bisa membetulkan & mencoba lagi.
      formError = e?.message || 'Gagal menyimpan. Coba lagi.';
    } finally {
      saving = false;
    }
  }
</script>

<Sheet title="Scan struk">
  <ol class="scan-steps" aria-label="Langkah scan struk">
    {#each ['Pilih foto', 'Baca struk', 'Periksa & simpan'] as label, i (label)}
      <li aria-current={step === i + 1 ? 'step' : undefined} class:is-done={step > i + 1} class:is-now={step === i + 1}>
        <span class="scan-steps__num">{#if step > i + 1}<Icon name="check" size="icon--sm" />{:else}{i + 1}{/if}</span>{label}
      </li>
    {/each}
  </ol>

  {#if phase === 'pick'}
    <p class="hint">Foto struk dibaca langsung di perangkat ini — gambar tidak dikirim ke server mana pun. Hasilnya selalu bisa kamu periksa dan edit sebelum disimpan.</p>

    <!-- Seret-jatuh hanya jalan pintas desktop; tombol di bawah selalu tersedia. -->
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div
      class="dropzone" class:is-drag={dragging}
      ondragover={(e) => { e.preventDefault(); dragging = true; }}
      ondragleave={() => (dragging = false)}
      ondrop={onDrop}
    >
      <Icon name="image" />
      <p>Seret gambar struk ke sini<br /><span class="hint">atau pakai tombol di bawah</span></p>
    </div>

    <div class="pick-actions">
      <button type="button" class="btn btn--lg pick-btn" onclick={() => cameraInput?.click()}>
        <Icon name="camera" /> Ambil foto
      </button>
      <button type="button" class="btn btn--lg btn--secondary pick-btn" onclick={() => fileInput?.click()}>
        <Icon name="image" /> Pilih gambar
      </button>
    </div>
    <p class="hint">JPG, PNG, atau WebP, maksimal 10 MB. Foto tegak, terang, dan seluruh struk terlihat memberi hasil terbaik.</p>
    {#if pickError}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{pickError}</div>{/if}

    <input bind:this={cameraInput} class="visually-hidden" type="file" accept="image/jpeg,image/png,image/webp" capture="environment" aria-label="Ambil foto struk dengan kamera"
      onchange={(e) => { handleFile(e.currentTarget.files?.[0]); e.currentTarget.value = ''; }} />
    <input bind:this={fileInput} class="visually-hidden" type="file" accept="image/jpeg,image/png,image/webp" aria-label="Pilih gambar struk"
      onchange={(e) => { handleFile(e.currentTarget.files?.[0]); e.currentTarget.value = ''; }} />

  {:else if phase === 'ocr'}
    <div class="preview" aria-busy="true">
      <img src={previewUrl} alt="Foto struk yang sedang dibaca" />
    </div>
    <div class="ocr-status">
      <p class="ocr-status__label" aria-live="polite">{progress.label} {progress.percent}%</p>
      <div class="progress" role="progressbar" aria-label="Progres membaca struk" aria-valuemin="0" aria-valuemax="100" aria-valuenow={progress.percent}>
        <div class="progress__bar" style:--pct={progress.percent}></div>
      </div>
      <p class="hint">Pembacaan pertama bisa memakan waktu beberapa detik. Gambar tetap di perangkat ini.</p>
    </div>
    <button type="button" class="btn btn--lg btn--secondary btn--block" onclick={cancelOcr}>Batalkan pembacaan</button>

  {:else}
    <h3 class="form-heading" tabindex="-1" bind:this={formHeading}>Periksa hasil bacaan</h3>
    {#if notice}
      <div class="banner {notice.kind === 'warn' ? 'banner--warning' : ''}" role="status">
        <Icon name={notice.kind === 'warn' ? 'alert' : 'check'} />
        <span class="banner__text">{notice.text}</span>
      </div>
    {/if}

    <div class="preview-row">
      {#if previewUrl}<img class="preview-thumb" src={previewUrl} alt="Foto struk{fileName ? `: ${fileName}` : ''}" />{/if}
      <div class="preview-row__side">
        <p class="hint">Bandingkan isian di bawah dengan foto struk. Semua kolom bisa diubah.</p>
        {#if receiptPhoto}
          <label class="keep-photo" for="struk-keep-photo">
            <input id="struk-keep-photo" type="checkbox" bind:checked={keepPhoto} />
            <span>Simpan foto ini sebagai <strong>bukti struk</strong> pada transaksi (diperkecil, hanya di perangkat ini, ikut cadangan). Bisa dilihat atau dihapus nanti dari detail transaksi.</span>
          </label>
        {:else if photoNote}<p class="hint">{photoNote}</p>{/if}
        <button type="button" class="btn btn--secondary retake" onclick={() => { phase = 'pick'; pickError = ''; }}>
          <Icon name="camera" /> Foto lain
        </button>
      </div>
    </div>

    {#if Object.keys(errors).length}
      <div class="banner banner--danger" role="alert" tabindex="-1" bind:this={errorSummary}>
        <Icon name="alert" />
        <span class="banner__text"><strong>Ada isian yang perlu dibetulkan:</strong>
          {#each Object.values(errors) as msg (msg)}<br />{msg}{/each}
        </span>
      </div>
    {/if}

    <AmountInput id="struk-amount" label="Total belanja" bind:value={amount} error={errors.amount} />

    <div class="field">
      <label class="field__label" for="struk-name">Toko / catatan</label>
      <input id="struk-name" class="input" bind:value={name} maxlength="80" autocomplete="off" placeholder="Misalnya: Toko Berkah Sejahtera" />
    </div>

    <div class="field">
      <span class="field__label" id="struk-bucket">Termasuk</span>
      <div class="choice-grid" role="group" aria-labelledby="struk-bucket">
        {#each ['need', 'want'] as b (b)}
          <button type="button" class="choice choice--{b}" aria-pressed={bucket === b} onclick={() => { bucket = b; errors.bucket = ''; }}>
            <span class="choice__icon"><Icon name={BUCKETS[b].icon} /></span>
            <span class="choice__title">{BUCKETS[b].label}</span>
            <span class="choice__check"><Icon name="check" size="icon--sm" /></span>
          </button>
        {/each}
      </div>
      {#if errors.bucket}<span class="err"><Icon name="alert" size="icon--sm" />{errors.bucket}</span>{/if}
    </div>

    <div class="two-col">
      <div class="field">
        <label class="field__label" for="struk-date">Tanggal</label>
        <input id="struk-date" class="input" type="date" bind:value={date} aria-invalid={errors.date ? 'true' : undefined} />
        {#if errors.date}<span class="err"><Icon name="alert" size="icon--sm" />{errors.date}</span>{/if}
      </div>
      {#if accounts.length}
        <div class="field">
          <label class="field__label" for="struk-acct">Dibayar dari</label>
          <div class="select">
            <select id="struk-acct" class="input" bind:value={accountId} aria-invalid={errors.account ? 'true' : undefined}>
              {#each accounts as a (a.id)}<option value={a.id}>{a.name}</option>{/each}
            </select>
            <Icon name="chevron-down" />
          </div>
          {#if errors.account}<span class="err"><Icon name="alert" size="icon--sm" />{errors.account}</span>{/if}
        </div>
      {/if}
    </div>

    <div class="field">
      <label class="field__label" for="struk-items">Item (ringkasan, bisa diedit)</label>
      <textarea id="struk-items" class="input input--area" bind:value={itemsText} rows="4" placeholder="Satu item per baris: nama item — nominal"></textarea>
    </div>

    {#if parsed}
      <details class="raw">
        <summary>Detail bacaan struk</summary>
        <dl class="raw__grid">
          {#if parsed.subtotal != null}<dt>Subtotal</dt><dd>{rp(parsed.subtotal)}</dd>{/if}
          {#if parsed.discount != null}<dt>Diskon</dt><dd>−{rp(parsed.discount)}</dd>{/if}
          {#if parsed.tax != null}<dt>Pajak/PPN</dt><dd>{rp(parsed.tax)}</dd>{/if}
          {#if parsed.paid != null}<dt>Dibayar</dt><dd>{rp(parsed.paid)}</dd>{/if}
          {#if parsed.change != null}<dt>Kembalian</dt><dd>{rp(parsed.change)}</dd>{/if}
        </dl>
        {#if parsed.rawText}<pre class="raw__text">{parsed.rawText}</pre>{/if}
      </details>
    {/if}

    {#if formError}<div class="err" role="alert"><Icon name="alert" size="icon--sm" />{formError}</div>{/if}
  {/if}

  {#snippet footer()}
    {#if phase === 'form'}
      <button type="button" class="btn btn--lg btn--block" aria-busy={saving} disabled={saving} onclick={submit}>
        {saving ? 'Menyimpan…' : 'Simpan transaksi'}
      </button>
    {:else}
      <p class="attribution">Pembacaan di perangkat dengan Tesseract OCR (Apache-2.0), bahasa Indonesia &amp; Inggris.</p>
    {/if}
  {/snippet}
</Sheet>

<style>
  .visually-hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
  .scan-steps { display: flex; gap: var(--space-8); list-style: none; margin: 0; padding: 0; }
  .scan-steps li { display: flex; align-items: center; gap: 6px; font: var(--fw-sm) var(--fs-xs) / var(--lh-xs) var(--font-sans); color: var(--color-text-muted); }
  .scan-steps__num { flex: none; display: grid; place-items: center; width: 24px; height: 24px; border-radius: var(--radius-pill); border: 1px solid var(--color-border-input); font-weight: 600; }
  .scan-steps li.is-now { color: var(--color-text); font-weight: 600; }
  .scan-steps li.is-now > span { background: var(--color-accent); border-color: var(--color-accent); color: var(--color-on-accent); }
  .scan-steps li.is-done > span { background: var(--color-accent-soft); border-color: var(--color-accent); color: var(--color-accent); }
  .dropzone {
    display: grid; place-items: center; gap: var(--space-8); text-align: center;
    min-height: 160px; padding: var(--space-20);
    border: 2px dashed var(--color-border-input); border-radius: var(--radius-lg);
    color: var(--color-text-muted); background: var(--color-surface);
    transition: border-color var(--motion-fast) var(--ease), background var(--motion-fast) var(--ease);
  }
  .dropzone.is-drag { border-color: var(--color-accent); background: var(--color-accent-soft); color: var(--color-text); }
  .dropzone p { margin: 0; font: var(--fw-base) var(--fs-base) / var(--lh-base) var(--font-sans); }
  .pick-actions { display: grid; grid-template-columns: 1fr 1fr; gap: var(--space-8); }
  .pick-btn { min-height: 56px; } /* target sentuh nyaman di Android (>=48dp) */
  .preview { display: grid; place-items: center; min-height: 240px; border: 1px solid var(--color-border); border-radius: var(--radius-lg); background: var(--color-surface-2); overflow: hidden; }
  .preview img { max-width: 100%; max-height: 320px; object-fit: contain; display: block; }
  .ocr-status { display: grid; gap: var(--space-8); }
  .ocr-status__label { margin: 0; font: 600 var(--fs-base) / var(--lh-base) var(--font-sans); font-variant-numeric: tabular-nums; }
  .form-heading { margin: 0; font: 600 var(--fs-lg) / var(--lh-lg) var(--font-sans); }
  .form-heading:focus-visible, .banner:focus-visible { outline: 2px solid var(--color-accent); outline-offset: 2px; }
  .preview-row { display: flex; gap: var(--space-12); align-items: flex-start; }
  .preview-thumb { width: 96px; height: 128px; object-fit: cover; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface-2); }
  .preview-row__side { display: grid; gap: var(--space-8); justify-items: start; }
  .preview-row__side .hint { margin: 0; }
  .retake { min-height: var(--touch-comfort); }
  .keep-photo { display: flex; gap: var(--space-8); align-items: flex-start; cursor: pointer;
    font: var(--fw-sm) var(--fs-sm) / var(--lh-sm) var(--font-sans); color: var(--color-text); }
  .keep-photo input { width: 22px; height: 22px; flex: none; accent-color: var(--color-accent); }
  .raw summary { min-height: var(--touch-comfort); display: flex; align-items: center; cursor: pointer; font: 600 var(--fs-sm) / var(--lh-sm) var(--font-sans); }
  .raw__grid { display: grid; grid-template-columns: 1fr auto; gap: 4px var(--space-16); margin: 0 0 var(--space-12); font: var(--fw-sm) var(--fs-sm) / var(--lh-sm) var(--font-sans); font-variant-numeric: tabular-nums; }
  .raw__grid dt { color: var(--color-text-muted); }
  .raw__grid dd { margin: 0; text-align: end; }
  .raw__text { margin: 0; padding: var(--space-12); max-height: 220px; overflow: auto; border: 1px solid var(--color-border); border-radius: var(--radius-md); background: var(--color-surface-2); font-size: var(--fs-xs); line-height: var(--lh-xs); white-space: pre-wrap; overflow-wrap: anywhere; }
  .attribution { margin: 0; text-align: center; font: var(--fw-sm) var(--fs-xs) / var(--lh-xs) var(--font-sans); color: var(--color-text-muted); }
  @media (prefers-reduced-motion: reduce) { .dropzone { transition: none; } }
</style>
