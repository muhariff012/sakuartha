<script>
  import Icon from '../components/Icon.svelte';
  import { api, friendly } from '../lib/api.js';
  import { app } from '../lib/state.svelte.js';
  import { askConfirm } from '../lib/ui.svelte.js';

  let pin = $state(''), msg = $state(''), wait = $state(Math.ceil((app.lock.retry_after_ms ?? 0) / 1000)), busy = $state(false);
  // Hitung mundur hanya berjalan saat terkunci; berhenti sendiri saat selesai.
  $effect(() => {
    if (wait <= 0) return;
    const t = setInterval(() => { wait -= 1; if (wait <= 0) msg = ''; }, 1000);
    return () => clearInterval(t);
  });
  function add(d) { if (!wait && pin.length < 6) { pin += d; msg = ''; if (pin.length === 6) submit(); } }
  const del = () => { pin = pin.slice(0, -1); };
  async function submit() {
    if (busy || pin.length < 4 || wait > 0) return;
    busy = true;
    try {
      const r = await api.verifyPin(pin);
      if (r.ok) { app.locked = false; return; }
      pin = ''; wait = Math.ceil(r.retry_after_ms / 1000);
      msg = wait > 0 ? `PIN salah. Coba lagi dalam ${wait} detik.` : 'PIN salah.';
    } catch (e) { msg = friendly(e); pin = ''; } finally { busy = false; }
  }
  const forgot = () => askConfirm({ title: 'Lupa PIN?', text: 'PIN tidak bisa dipulihkan dari dalam aplikasi. Hapus data aplikasi lewat Pengaturan Android, lalu pulihkan dari berkas backup Anda.', confirmLabel: 'Mengerti' });
</script>

<main class="screen screen--plain">
  <div class="pin">
    <Icon name="lock" size="icon--lg" />
    <h1 class="t-lg">Masukkan PIN</h1>
    <div class="pin__dots" role="img" aria-label="{pin.length} angka terisi">{#each Array(Math.max(4, pin.length)) as _, i (i)}<span class="pin__dot" data-filled={i < pin.length ? '' : undefined}></span>{/each}</div>
    <p class="muted t-sm" role="status" data-testid="pin-msg">{wait > 0 ? `Coba lagi dalam ${wait} detik.` : msg}</p>
    <div class="keypad">
      {#each [1, 2, 3, 4, 5, 6, 7, 8, 9] as n (n)}<button type="button" class="key" aria-label={String(n)} onclick={() => add(String(n))}>{n}</button>{/each}
      <span></span>
      <button type="button" class="key" aria-label="0" onclick={() => add('0')}>0</button>
      <button type="button" class="key key--plain" aria-label="Hapus satu angka" onclick={del}><Icon name="backspace" /></button>
    </div>
    <button type="button" class="btn btn--lg" disabled={pin.length < 4 || wait > 0} aria-busy={busy} onclick={submit} data-testid="pin-open">Buka</button>
    <button type="button" class="btn btn--ghost" onclick={forgot}>Lupa PIN?</button>
  </div>
</main>
