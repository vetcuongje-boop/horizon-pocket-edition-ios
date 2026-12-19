import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import assert from "node:assert/strict";
import { randomUUID, createHash } from "node:crypto";
const DATA = mkdtempSync(tmpdir() + "/starling-"),
  PORT = "18139",
  ORIGIN = "https://support.invalid",
  INITIAL_PASSWORD = randomUUID();
const child = spawn(process.execPath, ["server.mjs"], {
  env: { ...process.env, DATA, PORT, ORIGIN, INITIAL_PASSWORD },
  stdio: ["ignore", "pipe", "inherit"],
});
const request = (path, cookie = "", body, origin = ORIGIN) =>
  fetch(`http://127.0.0.1:${PORT}/${path}`, {
    method: body ? "POST" : "GET",
    headers: { cookie, origin, "x-starling": "1" },
    body,
  });
async function account(name, password = randomUUID()) {
  const r = await request(
    name === "support" ? "login" : "register",
    "",
    JSON.stringify({ name, password }),
  );
  assert.equal(r.status, 200);
  return r.headers.get("set-cookie").split(";")[0];
}
try {
  await Promise.race([
    once(child.stdout, "data"),
    once(child, "exit").then(() => {
      throw Error("startup");
    }),
  ]);
  const a = await account("alice"),
    b = await account("bob"),
    admin = await account("support", INITIAL_PASSWORD);
  assert.equal((await request("inbox", a)).status, 403);
  assert.equal(
    (await request("text", a, "{}", "https://other.invalid")).status,
    403,
  );
  assert.equal(
    (await request("text", a, JSON.stringify({ body: "lỗi khi mở thế giới" })))
      .status,
    200,
  );
  assert.equal((await request("messages?room=alice", b)).status, 403);
  assert.equal((await request("upload?name=..%2Ftest", b, "x")).status, 400);
  const data = Buffer.alloc(101 * 1024 * 1024, 39),
    hash = createHash("sha256").update(data).digest("hex");
  assert.equal((await request("upload?name=test.zip", a, data)).status, 200);
  assert.equal((await (await request("inbox", admin)).json())[0].room, "alice");
  const rows = await (await request("messages?room=alice", admin)).json();
  assert.equal(rows[1].bytes, data.length);
  const path = `file?room=alice&id=${rows[1].file}`;
  assert.equal((await request(path, b)).status, 403);
  assert.equal((await request(path)).status, 401);
  const check = createHash("sha256");
  for await (const chunk of (await request(path, admin)).body)
    check.update(chunk);
  assert.equal(check.digest("hex"), hash);
  assert.equal(
    (
      await request(
        "text?room=alice",
        admin,
        JSON.stringify({ body: "đã nhận" }),
      )
    ).status,
    200,
  );
  assert.equal(
    (await (await request("messages?after=" + rows[1].id, a)).json())[0].body,
    "đã nhận",
  );
  const png = Buffer.from(
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+AAAAgAB4iG8MwAAAABJRU5ErkJggg==",
    "base64",
  );
  assert.equal((await request("upload?name=photo.png", b, png)).status, 200);
  const [image] = await (await request("messages?room=bob", admin)).json();
  const photo = await request("file?room=bob&id=" + image.file, admin);
  assert.deepEqual(Buffer.from(await photo.arrayBuffer()), png);
  assert.equal(
    (await request("file?room=alice&id=" + image.file, a)).status,
    404,
  );
  await request("logout", a, "{}");
  assert.equal((await request("messages", a)).status, 401);
  console.log(
    "PASS: two isolated accounts, owner inbox and reply, 101 MiB SHA-256 roundtrip, cross-origin rejection, logout",
  );
} finally {
  child.kill();
  rmSync(DATA, { recursive: true, force: true });
}
