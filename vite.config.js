import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { readFileSync } from 'node:fs';

// Sprite ikon disisipkan SEKALI ke index.html saat build (tanpa permintaan jaringan).
// Blok <metadata> (manifes C2PA yang ditempelkan lingkungan pembuat berkas) dibuang.
function inlineSprite() {
  return {
    name: 'inline-sprite',
    transformIndexHtml(html) {
      const svg = readFileSync(new URL('./src/assets/icons.svg', import.meta.url), 'utf8')
        .replace(/<metadata>[\s\S]*?<\/metadata>/g, '').replace(/ xmlns:c2pa="[^"]*"/, '');
      return html.replace('<!--SPRITE-->', svg);
    },
  };
}

export default defineConfig({
  plugins: [svelte(), inlineSprite()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, host: false },
  build: { target: 'chrome84', outDir: 'dist', emptyOutDir: true, sourcemap: false, assetsInlineLimit: 0 }, // aset tidak boleh jadi data: URI (CSP)
});
