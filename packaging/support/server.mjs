// Single-process, single-origin service. Run behind a TLS reverse proxy.
import { DatabaseSync } from "node:sqlite";
import { createServer } from "node:http";
import { randomBytes, createHash, scrypt, timingSafeEqual } from "node:crypto";
import { promisify } from "node:util";
import {
  mkdirSync,
  readFileSync,
  createReadStream,
  createWriteStream,
  rmSync,
  readdirSync,
} from "node:fs";
import { pipeline } from "node:stream/promises";
import { join, resolve } from "node:path";
const origin = process.env.ORIGIN;
if (!origin || new URL(origin).origin !== origin || !/^https:\/\//.test(origin))
  throw Error("Set ORIGIN=https://support.example.org");
process.umask(0o077);
const dir = resolve(process.env.DATA || "./private"),
  files = join(dir, "files");
mkdirSync(files, { recursive: true });
const db = new DatabaseSync(join(dir, "support.db"));
db.exec(`PRAGMA journal_mode=WAL;
CREATE TABLE IF NOT EXISTS users(name TEXT PRIMARY KEY,salt TEXT,hash BLOB);
CREATE TABLE IF NOT EXISTS sessions(token TEXT PRIMARY KEY,name TEXT,expires INTEGER);
CREATE TABLE IF NOT EXISTS messages(id INTEGER PRIMARY KEY AUTOINCREMENT,room TEXT,sender TEXT,created INTEGER,body TEXT,file TEXT UNIQUE,label TEXT,bytes INTEGER);
CREATE INDEX IF NOT EXISTS timeline ON messages(room,id);`);
const sql = (q) => db.prepare(q),
  random = () => randomBytes(32).toString("hex"),
  digest = (s) => createHash("sha256").update(s).digest("hex");
const derive = (password, salt) =>
  promisify(scrypt)(password, salt, 64, { N: 32768, maxmem: 48 * 1024 ** 2 });
const owner = "support";
if (!sql("SELECT 1 FROM users WHERE name=?").get(owner)) {
  const pw = process.env.INITIAL_PASSWORD,
    salt = random();
  if (!pw || pw.length < 16 || pw.length > 128)
    throw Error(
      "Set INITIAL_PASSWORD (16–128 characters) for the first start only",
    );
  sql("INSERT INTO users VALUES(?,?,?)").run(
    owner,
    salt,
    await derive(pw, salt),
  );
}
delete process.env.INITIAL_PASSWORD;
const MiB = 1024 ** 2,
  max = 128 * MiB,
  diskLimit = Number(process.env.FILE_GIB || 20) * 1024 * MiB;
if (!Number.isSafeInteger(diskLimit) || diskLimit < max)
  throw Error("Invalid FILE_GIB");
const age = 30 * 86400000;
function purge() {
  sql("DELETE FROM sessions WHERE expires<?").run(Date.now());
  sql("DELETE FROM messages WHERE created<?").run(Date.now() - age);
  for (const f of readdirSync(files))
    if (
      /^[a-f0-9]{64}$/.test(f) &&
      !active.has(f) &&
      !sql("SELECT 1 FROM messages WHERE file=?").get(f)
    )
      rmSync(join(files, f), { force: true });
}
const active = new Map(),
  rates = new Map();
purge();
setInterval(purge, 3600000).unref();
setInterval(() => rates.clear(), 60000).unref();
function requireOk(ok, status = 400) {
  if (!ok) throw Object.assign(Error(), { status });
}
function limit(key, n) {
  let count = (rates.get(key) || 0) + 1;
  rates.set(key, count);
  requireOk(count <= n, 429);
}
async function json(req) {
  let parts = [],
    n = 0;
  for await (const b of req) {
    n += b.length;
    requireOk(n <= 24576, 413);
    parts.push(b);
  }
  try {
    return JSON.parse(Buffer.concat(parts));
  } catch {
    requireOk(false);
  }
}
const pages = new Map(
  [
    ["/", "text/html"],
    ["/app.js", "text/javascript"],
    ["/style.css", "text/css"],
  ].map(([path, type]) => [
    path,
    [
      type,
      readFileSync(
        new URL(path === "/" ? "index.html" : path.slice(1), import.meta.url),
      ),
    ],
  ]),
);
let hashing = 0;
const server = createServer(async (req, res) => {
  res.setHeader(
    "Content-Security-Policy",
    "default-src 'self'; object-src 'none'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
  );
  res.setHeader("Cache-Control", "no-store");
  res.setHeader("X-Content-Type-Options", "nosniff");
  res.setHeader("Referrer-Policy", "no-referrer");
  const send = (data) => {
    res.setHeader("Content-Type", "application/json");
    res.end(JSON.stringify(data));
  };
  try {
    const url = new URL(req.url, origin),
      path = url.pathname,
      post = req.method === "POST";
    requireOk(post || req.method === "GET", 405);
    if (!post && pages.has(path)) {
      const [type, data] = pages.get(path);
      res.setHeader("Content-Type", type + "; charset=utf-8");
      return res.end(data);
    }
    if (post)
      requireOk(
        req.headers.origin === origin && req.headers["x-starling"] === "1",
        403,
      );
    const token = digest(
      req.headers.cookie?.match(/(?:^|; )__Host-session=([a-f0-9]{64})/)?.[1] ||
        "",
    );
    const ip = req.headers["x-real-ip"] || req.socket.remoteAddress;
    if (post && ["/login", "/register"].includes(path)) {
      limit("auth:" + ip, 16);
      requireOk(hashing < 3, 429);
      const { name, password } = (await json(req)) || {};
      requireOk(
        typeof name === "string" &&
          /^[a-z0-9_]{3,32}$/.test(name) &&
          typeof password === "string" &&
          password.length >= 10 &&
          password.length <= 128,
      );
      const user = sql("SELECT * FROM users WHERE name=?").get(name),
        salt = user?.salt || random();
      requireOk(hashing < 3, 429);
      hashing++;
      let hash;
      try {
        hash = await derive(password, salt);
      } finally {
        hashing--;
      }
      if (path === "/register") {
        limit("register:" + ip, 4);
        requireOk(
          sql("INSERT OR IGNORE INTO users VALUES(?,?,?)").run(name, salt, hash)
            .changes,
          409,
        );
      } else requireOk(user && timingSafeEqual(hash, user.hash), 401);
      const key = random();
      sql("INSERT INTO sessions VALUES(?,?,?)").run(
        digest(key),
        name,
        Date.now() + 7 * 86400000,
      );
      res.setHeader(
        "Set-Cookie",
        `__Host-session=${key}; Secure; HttpOnly; SameSite=Strict; Path=/; Max-Age=604800`,
      );
      return send({ name });
    }
    const me = sql("SELECT name FROM sessions WHERE token=? AND expires>?").get(
      token,
      Date.now(),
    )?.name;
    requireOk(me, 401);
    if (post && path === "/logout") {
      sql("DELETE FROM sessions WHERE token=?").run(token);
      return send({});
    }
    if (!post && path === "/me") return send({ name: me });
    if (!post && path === "/inbox") {
      requireOk(me === owner, 403);
      return send(
        sql(
          "SELECT room,max(id) AS last FROM messages GROUP BY room ORDER BY last DESC",
        ).all(),
      );
    }
    const room = url.searchParams.get("room") || me;
    requireOk(
      room !== owner &&
        (me === owner || me === room) &&
        sql("SELECT 1 FROM users WHERE name=?").get(room),
      403,
    );
    if (!post && path === "/messages") {
      const after = Number(url.searchParams.get("after") || 0);
      requireOk(Number.isSafeInteger(after) && after >= 0);
      return send(
        sql(
          "SELECT * FROM messages WHERE room=? AND id>? ORDER BY id LIMIT 80",
        ).all(room, after),
      );
    }
    if (!post && path === "/file") {
      const f = sql("SELECT * FROM messages WHERE room=? AND file=?").get(
        room,
        url.searchParams.get("id") || "",
      );
      requireOk(f, 404);
      res.setHeader("Content-Type", "application/octet-stream");
      res.setHeader("Content-Length", f.bytes);
      res.setHeader(
        "Content-Disposition",
        `attachment; filename*=UTF-8''${encodeURIComponent(f.label)}`,
      );
      await pipeline(createReadStream(join(files, f.file)), res);
      return;
    }
    requireOk(post && ["/text", "/upload"].includes(path), 404);
    limit("send:" + me, 40);
    const insert = (body, file, label, bytes) =>
      sql(
        "INSERT INTO messages(room,sender,created,body,file,label,bytes) VALUES(?,?,?,?,?,?,?)",
      ).run(room, me, Date.now(), body, file, label, bytes);
    if (path === "/text") {
      const body = (await json(req))?.body;
      requireOk(typeof body === "string" && body.trim() && body.length <= 4000);
      insert(body.trim(), null, null, 0);
      return send({});
    }
    const label = url.searchParams.get("name"),
      bytes = Number(req.headers["content-length"]);
    requireOk(
      label &&
        label.length <= 200 &&
        !/[\\/\x00-\x1f\u202a-\u202e]/.test(label),
    );
    requireOk(Number.isSafeInteger(bytes) && bytes > 0 && bytes <= max, 413);
    requireOk(
      active.size < 8 && ![...active.values()].some((v) => v.me === me),
      429,
    );
    const used = sql(
      "SELECT coalesce(sum(bytes),0) AS n FROM messages WHERE sender=?",
    ).get(me).n;
    const total = sql("SELECT coalesce(sum(bytes),0) AS n FROM messages").get()
      .n;
    requireOk(
      (me === owner || used + bytes <= 512 * MiB) &&
        total + bytes + [...active.values()].reduce((n, v) => n + v.bytes, 0) <=
          diskLimit,
      507,
    );
    const file = random(),
      dest = join(files, file);
    active.set(file, { me, bytes });
    try {
      const stream = createWriteStream(dest, { flags: "wx" });
      await pipeline(req, stream);
      requireOk(stream.bytesWritten === bytes);
      insert("", file, label, bytes);
    } catch (e) {
      rmSync(dest, { force: true });
      throw e;
    } finally {
      active.delete(file);
    }
    return send({});
  } catch (e) {
    if (!res.headersSent) {
      res.statusCode = e.status || 500;
      send({ error: res.statusCode });
    } else res.destroy();
  }
});
server.requestTimeout = 900000;
server.listen(Number(process.env.PORT || 8080), "127.0.0.1", () =>
  console.log("Support ready"),
);
