// Lembar (dialog), konfirmasi, snackbar. Tiap lembar yang dibuka mendorong satu entri riwayat, sehingga Kembali Android menutupnya dulu.
// Penutupan dianimasikan keluar dulu (kelas *-leaving di responsive.css, keluar ~65% durasi masuk);
// keadaan akhir tidak bergantung pada animationend: timer di sini yang membersihkan state.
// prefers-reduced-motion: tanpa jeda, langsung bersih.
export const ui = $state({ sheet: null, sheetLeaving: false, confirm: null, confirmLeaving: false, toast: null, toastLeaving: false });
let seq = 0, pushed = false;
let sheetTimer = 0, confirmTimer = 0, toastTimer = 0, toastLeaveTimer = 0;

const reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const leaveMs = (ms) => (reduced() ? 0 : ms);

export function openSheet(name, props = {}) {
  clearTimeout(sheetTimer); ui.sheetLeaving = false; // buka lagi di tengah animasi keluar: batalkan penutupan
  ui.sheet = { name, props, id: ++seq };
  if (!pushed) { history.pushState({ sheet: true }, ''); pushed = true; }
}
function finishSheet() {
  sheetTimer = 0; ui.sheet = null; ui.sheetLeaving = false;
  if (pushed) { pushed = false; history.back(); }
}
export function closeSheet(instant = false) {
  if (!ui.sheet || ui.sheetLeaving) return;
  if (instant) { finishSheet(); return; }
  ui.sheetLeaving = true;
  sheetTimer = setTimeout(finishSheet, leaveMs(190));
}
window.addEventListener('popstate', () => {
  // Kembali Android: entri riwayat lembar sudah terpop; animasikan keluar tanpa history.back() lagi.
  if (ui.sheet) { pushed = false; if (!ui.sheetLeaving) { ui.sheetLeaving = true; sheetTimer = setTimeout(finishSheet, leaveMs(190)); } }
  if (ui.confirm) closeConfirm();
});
export function askConfirm(opts) { clearTimeout(confirmTimer); ui.confirmLeaving = false; ui.confirm = opts; }
export function closeConfirm() {
  if (!ui.confirm || ui.confirmLeaving) return;
  ui.confirmLeaving = true;
  confirmTimer = setTimeout(() => { ui.confirm = null; ui.confirmLeaving = false; }, leaveMs(180));
}
export function toast(text, action = null, ms = 6000) {
  clearTimeout(toastTimer); clearTimeout(toastLeaveTimer); ui.toastLeaving = false;
  ui.toast = { text, action, id: ++seq };
  toastTimer = setTimeout(dismissToast, ms);
}
export function dismissToast() {
  clearTimeout(toastTimer);
  if (!ui.toast || ui.toastLeaving) return;
  ui.toastLeaving = true;
  toastLeaveTimer = setTimeout(() => { ui.toast = null; ui.toastLeaving = false; }, leaveMs(180));
}

// Deteksi platform tanpa izin/plugin baru: keberadaan jembatan Tauri + UA WebView.
// Hasilnya class di <body> (platform-android / platform-desktop / platform-web) sebagai pelengkap
// breakpoint lebar layar: jendela desktop sempit tetap memakai tata letak mobile, tablet Android
// lebar tetap memakai sidebar. CSS memakai class ini hanya untuk idiom platform (hover, scrollbar).
export function initPlatform() {
  const ua = navigator.userAgent || '';
  const tauri = '__TAURI_INTERNALS__' in window || '__TAURI__' in window;
  const android = /Android/i.test(ua);
  const platform = android ? 'android' : tauri ? 'desktop' : 'web';
  document.body.classList.add('platform-' + platform);
  document.body.dataset.platform = platform;
  document.body.dataset.tauri = tauri ? 'true' : 'false';
  document.body.dataset.pointer = matchMedia('(pointer: coarse)').matches ? 'coarse' : 'fine';
  return platform;
}
