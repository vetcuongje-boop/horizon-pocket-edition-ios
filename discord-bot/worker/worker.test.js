import test from 'node:test';
import assert from 'node:assert/strict';
import worker from './luros.mjs';
import { loadImage } from '@napi-rs/canvas';
const pair = await crypto.subtle.generateKey('Ed25519', true, [
  'sign',
  'verify',
]);
const env = {
  APP_ID: '123',
  PUBLIC_KEY: Buffer.from(
    await crypto.subtle.exportKey('raw', pair.publicKey),
  ).toString('hex'),
};
async function call(name, ctx = {}) {
  const body = JSON.stringify({
    type: 2,
    application_id: '123',
    guild_id: '4',
    member: { permissions: '0', user: { username: 'luros' } },
    data: { name, options: [{ value: 'Xin chào' }] },
  });
  const ts = String(Math.floor(Date.now() / 1000));
  const sig = await crypto.subtle.sign(
    'Ed25519',
    pair.privateKey,
    new TextEncoder().encode(ts + body),
  );
  return worker.fetch(
    new Request('https://example.org', {
      method: 'POST',
      body,
      headers: {
        'x-signature-ed25519': Buffer.from(sig).toString('hex'),
        'x-signature-timestamp': ts,
      },
    }),
    env,
    ctx,
  );
}
test('unsigned denied', async () =>
  assert.equal(
    (
      await worker.fetch(
        new Request('https://example.org', { method: 'POST' }),
        env,
        {},
      )
    ).status,
    401,
  ));
test('menu', async () =>
  assert.match((await (await call('menu')).json()).data.content, /\/setup/));
test('setup requires permission', async () =>
  assert.match((await (await call('setup')).json()).data.content, /Cần quyền/));
test('PNG webhook', async (t) => {
  let done, bytes;
  t.mock.method(globalThis, 'fetch', async (url, init) => {
    bytes = Buffer.from(await init.body.get('files[0]').arrayBuffer());
    return Response.json({});
  });
  const response = await call('taoanh', {
    waitUntil(p) {
      done = p;
    },
  });
  assert.equal((await response.json()).type, 5);
  await done;
  assert.equal((await loadImage(bytes)).width, 720);
});
