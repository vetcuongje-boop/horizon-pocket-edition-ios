import test from 'node:test';
import assert from 'node:assert/strict';
import { DatabaseSync } from 'node:sqlite';
import { provisioner, definition } from './slash.js';
import { PermissionFlagsBits as P } from 'discord.js';
test('setup reuses channels after restart and restores missing ones', async () => {
  const db = new DatabaseSync(':memory:'),
    cache = new Map();
  let n = 0;
  const guild = {
    id: 'g',
    channels: {
      cache,
      async create(opts) {
        const channel = { ...opts, id: String(++n) };
        cache.set(channel.id, channel);
        return channel;
      },
    },
  };
  const first = await provisioner(db, new Set())(guild);
  const ids = new Set(),
    again = provisioner(db, ids);
  assert.deepEqual(await again(guild), first);
  assert.equal(n, 4);
  assert.equal(ids.size, 3);
  cache.delete(first.stats.id);
  const restored = await again(guild);
  assert.equal(n, 5);
  assert.equal(restored.stats.parent, first.category.id);
});
test('slash permissions and options', () => {
  assert.equal(
    definition('setup', 'Kênh').defaultMemberPermissions,
    P.ManageGuild,
  );
  assert.equal(definition('imlang', 'Tắt tiếng').options[1].max_value, 1440);
  assert.equal(definition('taoanh', 'Ảnh').options[0].required, true);
});
