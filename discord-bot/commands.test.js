import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DatabaseSync } from 'node:sqlite';
import { commands } from './commands.js';
const run = commands(new DatabaseSync(':memory:'));
const m = { mentions: { users: { first: () => null } } };
test('tasks isolated', () => {
  run(m, '!todo đào đá', 'a');
  assert.equal(run(m, '!list', 'b'), 'Danh sách trống.');
  assert.equal(run(m, '!list', 'a'), '1. đào đá');
  run(m, '!done 1', 'a');
  assert.equal(run(m, '!list', 'a'), 'Danh sách trống.');
});
test('utilities', () => {
  assert.equal(run(m, '!calc -4*3'), '= -12');
  assert.equal(run(m, '!nether -9 16'), 'X Z: -2 2');
  assert.equal(run(m, '!stack 130'), '2 chồng + 2 món');
  assert.equal(run(m, '!roll 1'), '🎲 1');
});
