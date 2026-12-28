// Notifikasi sistem lokal (opt-in). Jalur utama: plugin Tauri notification
// (Android/desktop/Linux, tanpa internet). Cadangan: Web Notification bila
// plugin tidak tersedia (mis. pratinjau browser). Izin HANYA diminta lewat
// requestNotifyPermission(), yang hanya dipanggil saat pengguna menyalakan
// pengingat di Pengaturan — tidak pernah otomatis.
const inTauri = () => '__TAURI_INTERNALS__' in window || '__TAURI__' in window;

async function plugin() {
  if (!inTauri()) return null;
  try { return await import('@tauri-apps/plugin-notification'); } catch { return null; }
}

/** 'granted' | 'denied' | 'default' | 'unsupported' — tanpa meminta izin. */
export async function notifyPermission() {
  const p = await plugin();
  if (p) { try { return (await p.isPermissionGranted()) ? 'granted' : 'default'; } catch { /* lanjut ke web */ } }
  return typeof Notification === 'undefined' ? 'unsupported' : Notification.permission;
}

/** Minta izin sistem. Panggil HANYA dari tindakan eksplisit pengguna. */
export async function requestNotifyPermission() {
  const p = await plugin();
  if (p) {
    try {
      if (await p.isPermissionGranted()) return 'granted';
      return await p.requestPermission();
    } catch { /* lanjut ke web */ }
  }
  if (typeof Notification === 'undefined') return 'unsupported';
  if (Notification.permission === 'default') return Notification.requestPermission();
  return Notification.permission;
}

/** Kirim satu notifikasi sistem bila izin sudah diberikan. Mengembalikan true bila terkirim. */
export async function sendSystemNotification(title, body) {
  const p = await plugin();
  if (p) {
    try {
      if (!(await p.isPermissionGranted())) return false;
      p.sendNotification({ title, body });
      return true;
    } catch { /* lanjut ke web */ }
  }
  if (typeof Notification !== 'undefined' && Notification.permission === 'granted') {
    try { new Notification(title, { body }); return true; } catch { return false; }
  }
  return false;
}
