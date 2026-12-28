import { test } from 'node:test';
import assert from 'node:assert/strict';
import { healthScore, insights } from '../src/lib/wawasan.js';

test('skor sehat untuk surplus dan tabungan tercapai', () => {
  const s = healthScore({ income: 5000000, expense: 2150000, saved: 1000000, saveTarget: 1000000, billsTotal: 3, billsPaid: 3 });
  assert.ok(s.total >= 90, `skor ${s.total}`);
  assert.equal(s.label, 'Sangat sehat');
});
test('skor rendah untuk defisit dan kuota lewat', () => {
  const s = healthScore({ income: 3000000, expense: 3600000, saved: 0, saveTarget: 600000, needOver: 100000, wantOver: 200000, billsTotal: 2, billsPaid: 0 });
  assert.ok(s.total < 40, `skor ${s.total}`);
});
test('tanpa data tidak mengarang skor', () => {
  assert.equal(healthScore({}), null);
});
test('wawasan menyebut sisa yang bisa disisihkan', () => {
  const out = insights({ income: 5000000, expense: 2150000 }, (n) => `Rp${n}`);
  assert.match(out[0].title, /menyisihkan Rp2850000/);
});
