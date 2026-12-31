// Simulasi end-to-end lokal: UI hasil `npm run build` di browser headless, IPC diteruskan
// devserver (cargo build -p keuangan-core --example devserver) ke inti Rust + SQLite asli.
// Pemakaian: CHROME_PATH=/path/brave-atau-chromium npm run e2e
import { createRequire } from 'node:module';
import { spawn } from 'node:child_process';
import { rmSync, mkdirSync } from 'node:fs';
const require = createRequire(new URL('../package.json', import.meta.url));
const puppeteer = require('puppeteer-core');
const PROJ = new URL('..', import.meta.url).pathname.replace(/\/$/, '');
const OUT = process.env.E2E_OUT || '/tmp/saku-sim-out'; mkdirSync(OUT, { recursive: true });
rmSync('/tmp/saku-sim.db', { force: true });
const server = spawn(`${PROJ}/src-tauri/target/debug/examples/devserver`, [`${PROJ}/dist`, '/tmp/saku-sim.db', '8931'], { stdio: ['ignore', 'pipe', 'pipe'] });
await new Promise((res, rej) => { server.stderr.on('data', d => { if (String(d).includes('READY')) res(); }); server.on('exit', rej); setTimeout(rej, 10000); });
const browser = await puppeteer.launch({ executablePath: process.env.CHROME_PATH || '/usr/bin/chromium', headless: true, args: ['--no-sandbox', '--disable-gpu'] });
const page = await browser.newPage();
await page.setViewport({ width: 390, height: 844, isMobile: true, hasTouch: true });
const errors = [];
page.on('console', m => { if (m.type() === 'error') errors.push('console: ' + m.text()); });
page.on('pageerror', e => errors.push('pageerror: ' + e.message));
await page.evaluateOnNewDocument(() => {
  let cb = 0;
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main' } },
    transformCallback: (fn) => { const id = ++cb; window[`_${id}`] = fn; return id; },
    invoke: async (cmd, args) => {
      if (cmd.startsWith('plugin:')) return null;
      const r = await fetch('/__invoke/' + cmd, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(args?.input ?? {}) });
      const v = await r.json().catch(() => null);
      if (!r.ok) throw v;
      return v;
    },
  };
});
const log = [];
const check = (name, ok, extra = '') => { log.push(`${ok ? 'PASS' : 'FAIL'} ${name} ${extra}`); if (!ok) process.exitCode = 1; };
const sleep = ms => new Promise(r => setTimeout(r, ms));
await page.goto('http://127.0.0.1:8931/', { waitUntil: 'networkidle0' });
await page.waitForSelector('[data-testid="ob-start"]');
await page.screenshot({ path: `${OUT}/01-onboarding.png` });
await page.click('[data-testid="ob-start"]');
await page.type('#ob-name', 'Raka');
await page.click('[data-testid="ob-next-name"]');
await page.click('[data-testid="ob-next-concept"]');
await page.click('[data-testid="ob-next-ratio"]');
await page.type('#ob-wallet-name', 'Tunai');
const opening = await page.$('#ob-opening'); await opening.click(); await opening.type('500000');
await page.click('[data-testid="ob-next-wallet"]');
await page.click('[data-testid="ob-finish"]');
await page.waitForSelector('[data-testid="balance"]', { timeout: 8000 });
await sleep(1800);
let bal = await page.$eval('[data-testid="balance"]', e => e.textContent.trim());
check('onboarding selesai, saldo awal tampil', /500/.test(bal), bal);
await page.screenshot({ path: `${OUT}/02-beranda-awal.png` });
// Catat pemasukan via UI (FAB)
await page.evaluate(()=>document.querySelector('[data-testid="fab"]')?.click());
await sleep(500);
const segBtns = await page.$$('.segmented button');
for (const b of segBtns) { const t = await b.evaluate(e => e.textContent); if (/Pemasukan/i.test(t)) await b.click(); }
await sleep(300);
const amt = await page.$('#catat-amount') || await page.$('input[inputmode="numeric"]');
await amt.click(); await amt.type('3000000');
await page.type('#catat-name', 'Gaji bulanan');
await page.evaluate(() => [...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Simpan')?.click());
await sleep(900);
bal = await page.$eval('[data-testid="balance"]', e => e.textContent.trim()).catch(() => '');
check('pemasukan UI tersimpan, saldo 3,5jt', /3\.500\.000|3,500,000/.test(bal), bal);
// Catat pengeluaran via UI
await page.evaluate(()=>document.querySelector('[data-testid="fab"]')?.click()); await sleep(500);
const amt2 = await page.$('#catat-amount') || await page.$('input[inputmode="numeric"]');
await amt2.click(); await amt2.type('75000');
await page.type('#catat-name', 'Makan siang');
await page.evaluate(()=>[...document.querySelectorAll('button')].find(b=>/Kebutuhan/.test(b.textContent))?.click()); await sleep(300);
await page.evaluate(() => [...document.querySelectorAll('button')].find(b => b.textContent.trim() === 'Simpan')?.click());
await sleep(900);
bal = await page.$eval('[data-testid="balance"]', e => e.textContent.trim()).catch(() => '');
check('pengeluaran UI tersimpan, saldo 3.425.000', /3\.425\.000/.test(bal), bal);
await page.screenshot({ path: `${OUT}/03-beranda-transaksi.png` });
// Seed transaksi beberapa hari via dispatch asli agar grafik laporan ada isi
const seedErr = await page.evaluate(async () => { try {
  const inv = window.__TAURI_INTERNALS__.invoke;
  const b = await inv('bootstrap', {});
  const acc = b.accounts[0].id;
  const today = new Date();
  for (let i = 1; i <= 6; i++) {
    const d = new Date(today - i * 864e5).toISOString().slice(0, 10);
    await inv('add_transaction', { input: { kind: 'expense', amount: 40000 + i * 15000, name: 'Belanja ' + i, bucket: 'need', source: 'gaji', account_id: acc, occurred_on: d } });
    if (i % 2 === 0) await inv('add_transaction', { input: { kind: 'income', amount: 250000, name: 'Sampingan ' + i, bucket: null, source: 'lainnya', account_id: acc, occurred_on: d } });
  }
} catch(e){ return JSON.stringify(e); } return ''; });
console.log('seedErr', seedErr);
await page.reload({ waitUntil: 'networkidle0' }); await sleep(800);
// Navigasi bawah: hitung slot
const navCount = await page.evaluate(() => document.querySelectorAll('.bottom-nav .nav-item, .bottom-nav .nav-plus').length);
check('navigasi bawah tepat 5 slot', navCount === 5, 'buttons=' + navCount);
async function clickNav(label) {
  const ok = await page.evaluate((label) => {
    const a = document.querySelector(`a[href="#/${label}"]`);
    if (a) { a.click(); return true; } return false;
  }, label);
  await sleep(900); return ok;
}
check('ke Laporan/Wawasan', await clickNav('laporan'));
const chart = await page.evaluate(() => ({
  paths: document.querySelectorAll('svg path').length,
  text: document.body.innerText.slice(0, 400),
}));
check('grafik garis laporan tampil', chart.paths >= 2, 'paths=' + chart.paths);
await page.screenshot({ path: `${OUT}/04-laporan.png` });
await page.evaluate(()=>{ location.hash='#/riwayat'; }); await sleep(900);
check('ke Riwayat', await page.evaluate(()=>location.hash.includes('riwayat')));
const hist = await page.evaluate(() => document.body.innerText.includes('Makan siang'));
check('riwayat memuat transaksi UI', hist);
await page.screenshot({ path: `${OUT}/05-riwayat.png` });
check('ke Rencana', await clickNav('rencana'));
await page.screenshot({ path: `${OUT}/06-rencana.png` });
check('ke Lainnya', await clickNav('lainnya'));
await sleep(400);
await page.evaluate(()=>{ location.hash='#/lainnya/pengaturan'; });
await sleep(900);
await page.screenshot({ path: `${OUT}/07-pengaturan.png` });
// Pilih USD -> alert online harus muncul (jangan konfirmasi agar tidak fetch keluar)
const usdClicked = await page.evaluate(() => {
  const b = [...document.querySelectorAll('button')].find(x => /Dollar AS|USD/.test(x.textContent));
  if (b) { b.click(); return 'button:' + b.textContent.trim(); }
  return '';
});
await sleep(800);
const fxDialog = await page.$('[data-testid="fx-online-dialog"]');
check('pilih USD memunculkan alert online', !!fxDialog, usdClicked);
await page.screenshot({ path: `${OUT}/08-alert-usd.png` });
// Batalkan dialog bila ada tombol batal
await page.evaluate(() => [...document.querySelectorAll('button')].find(b => /batal/i.test(b.textContent))?.click());
await sleep(400);
// Overflow horizontal?
const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
check('tidak ada overflow horizontal', overflow <= 0, 'overflow=' + overflow);
check('tidak ada error console/page', errors.length === 0, errors.join(' | ').slice(0, 500));
console.log(log.join('\n'));
await browser.close();
server.kill();
