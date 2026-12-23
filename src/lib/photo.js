// Perkecil foto di perangkat ini menjadi data URL JPEG agar basis data & cadangan
// tidak membengkak. Tanpa izin baru: kamera/galeri lewat pemilih berkas sistem.
export async function compressPhoto(file, { maxSide = 900, quality = 0.72, maxChars = 580_000 } = {}) {
  let bitmap;
  if (typeof createImageBitmap === 'function') {
    bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' }).catch(() => createImageBitmap(file));
  } else {
    bitmap = await new Promise((resolve, reject) => {
      const img = new Image(), url = URL.createObjectURL(file);
      img.onload = () => { URL.revokeObjectURL(url); resolve(img); };
      img.onerror = () => { URL.revokeObjectURL(url); reject(new Error('foto tidak terbaca')); };
      img.src = url;
    });
  }
  const w = bitmap.width, h = bitmap.height;
  let side = maxSide, q = quality, out = '';
  // Turunkan mutu/ukuran bertahap sampai muat batas backend (600 ribu karakter),
  // supaya foto struk besar tetap tersimpan, bukan ditolak saat Simpan.
  for (let attempt = 0; attempt < 6; attempt++) {
    const scale = Math.min(1, side / Math.max(w, h));
    const canvas = document.createElement('canvas');
    canvas.width = Math.max(1, Math.round(w * scale));
    canvas.height = Math.max(1, Math.round(h * scale));
    const ctx = canvas.getContext('2d');
    ctx.fillStyle = '#fff'; ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    out = canvas.toDataURL('image/jpeg', q);
    if (out.length <= maxChars) break;
    q = Math.max(0.45, q - 0.09);
    side = Math.round(side * 0.82);
  }
  bitmap.close?.();
  if (out.length > maxChars) throw new Error('foto terlalu besar');
  return out;
}
