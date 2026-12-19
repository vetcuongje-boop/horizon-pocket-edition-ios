import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DatabaseSync } from 'node:sqlite';
import { stats, image, day } from './dashboard.js';
test('mốc 100, không lặp khi ra vào, gửi lại nếu lỗi', async () => {
  const db = new DatabaseSync(':memory:'),
    s = stats(db),
    out = [];
  s.setup('g', 'ch', 99);
  await assert.rejects(
    s.publish('g', 100, async () => {
      throw Error();
    }),
  );
  for (const n of [100, 99, 100, 302])
    await s.publish('g', n, (i) => out.push(i));
  s.setup('g', 'ch2', 100);
  assert.equal(stats(db).get('g').peak, 300);
  assert.deepEqual(out, [100, 200, 300]);
});
test('ngày Việt Nam và ảnh', () => {
  const s = stats(new DatabaseSync(':memory:')),
    now = Date.parse('2026-12-10T17:00Z');
  assert.equal(day(now), '2026-12-11');
  s.record('a', true, now - 1);
  s.record('a', false, now);
  const rows = s.rows('a', now);
  assert.equal(rows[5].joins, 1);
  assert.equal(rows[6].leaves, 1);
  assert.equal(s.rows('b', now)[5].joins, 0);
  for (const welcome of [true, false])
    assert.equal(
      image({
        title: 'Báo cáo',
        name: 'Thử',
        total: 100,
        rows,
        welcome,
      }).readUInt32BE(16),
      1200,
    );
});
