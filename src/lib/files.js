// Backup dan ekspor lewat pemilih berkas sistem Android (SAF): tidak butuh izin storage.
import { save, open } from '@tauri-apps/plugin-dialog';
import { writeTextFile, readTextFile, writeFile } from '@tauri-apps/plugin-fs';

/** true bila tersimpan, false bila pengguna membatalkan. */
export async function saveText(defaultName, text, ext, label) {
  const path = await save({ defaultPath: defaultName, filters: [{ name: label, extensions: [ext] }] });
  if (!path) return false;
  await writeTextFile(path, text);
  return true;
}
export async function saveBytes(defaultName, base64, ext, label) {
  const path = await save({ defaultPath: defaultName, filters: [{ name: label, extensions: [ext] }] });
  if (!path) return false;
  const bin = atob(base64), bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  await writeFile(path, bytes);
  return true;
}
/** Isi berkas teks yang dipilih, atau null bila dibatalkan. */
export async function pickText(ext, label) {
  const path = await open({ multiple: false, directory: false, filters: [{ name: label, extensions: [ext] }] });
  if (!path || Array.isArray(path)) return null;
  return await readTextFile(path);
}
export const stamp = () => { const d = new Date(), p = (n) => String(n).padStart(2, '0'); return `${d.getFullYear()}${p(d.getMonth() + 1)}${p(d.getDate())}-${p(d.getHours())}${p(d.getMinutes())}`; };
