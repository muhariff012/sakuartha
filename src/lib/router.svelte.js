// Router hash kecil. Dari Beranda ke tab lain memakai push; antar tab memakai replace, sehingga
// tombol Kembali Android dari tab menuju Beranda lalu keluar.
// `dir` = arah perpindahan layar untuk animasi: 1 maju (masuk dari kanan), -1 mundur, 0 netral.
const TABS = ['/beranda', '/laporan', '/rencana', '/lainnya'];
const read = () => location.hash.replace(/^#/, '') || '/beranda';

function direction(from, to) {
  if (!from || from === to) return 0;
  const a = TABS.indexOf(from), b = TABS.indexOf(to);
  if (a >= 0 && b >= 0) return Math.sign(b - a);
  if (to.startsWith(from + '/')) return 1; // masuk sub-layar (mis. Lainnya -> Dompet)
  if (from.startsWith(to + '/')) return -1; // kembali ke induknya
  if (b >= 0) return -1; // dari sub-layar ke tab mana pun terasa mundur
  return 1;
}

export const router = $state({ path: read(), dir: 0 });
function setPath(next) {
  if (next === router.path) return;
  router.dir = direction(router.path, next);
  router.path = next;
}
window.addEventListener('hashchange', () => setPath(read()));
export function go(path) { location.hash = path; }
export function replace(path) { history.replaceState(history.state, '', '#' + path); setPath(path); }
export function goTab(path) { if (router.path === path) return; if (router.path === '/beranda') go(path); else replace(path); }
