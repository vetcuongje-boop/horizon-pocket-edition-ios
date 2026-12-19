import { card } from './card.js';
const api = 'https://discord.com/api/v10';
const commands = {
  menu: 'Danh sách lệnh',
  setup: 'Tạo ba kênh cộng đồng công khai',
  phantich: 'Ảnh tổng thành viên và số đang trực tuyến ước tính',
  taoanh: 'Tạo thẻ chữ PNG',
  tungxu: 'Tung đồng xu',
  gio: 'Giờ Việt Nam',
  xucxac: 'Đổ xúc xắc',
  gioithieu: 'Liên kết luros',
  diemdanh: 'Nhận 50 xu mỗi ngày',
  hoso: 'Xem số xu',
};
const reply = (content) =>
  Response.json({
    type: 4,
    data: { content, flags: 64, allowed_mentions: { parse: [] } },
  });
const hex = (s) => Uint8Array.from(s.match(/../g), (x) => parseInt(x, 16));
async function discord(env, path, method = 'GET', body, webhook = false) {
  const headers = webhook ? {} : { Authorization: 'Bot ' + env.DISCORD_TOKEN };
  if (body && !(body instanceof FormData)) {
    headers['Content-Type'] = 'application/json';
    body = JSON.stringify(body);
  }
  const r = await fetch(api + path, { method, headers, body });
  if (!r.ok) throw Error('Discord ' + r.status);
  return r.status === 204 ? null : r.json();
}
async function install(env) {
  for (const sql of [
    'CREATE TABLE IF NOT EXISTS rooms(g TEXT PRIMARY KEY,category TEXT,chat TEXT,stats TEXT,help TEXT,peak INTEGER)',
    'CREATE TABLE IF NOT EXISTS users(g TEXT,u TEXT,coins INTEGER,last TEXT,PRIMARY KEY(g,u))',
  ])
    await env.DB.prepare(sql).run();
  const path = `/applications/${env.APP_ID}/commands`;
  const existing = await discord(env, path);
  // Upsert owned commands only, preserving any unrelated global commands.
  for (const [name, description] of Object.entries(commands)) {
    if (existing.some((c) => c.name === name && c.description === description))
      continue;
    const cmd = { name, description, contexts: [0] };
    if (name === 'setup') cmd.default_member_permissions = '48';
    if (name === 'taoanh')
      cmd.options = [
        {
          name: 'chu',
          description: 'Nội dung ngắn',
          type: 3,
          required: true,
          max_length: 16,
        },
      ];
    await discord(env, path, 'POST', cmd);
  }
}
function attachment(image) {
  const data = new FormData();
  data.set('files[0]', image, 'luros.png');
  return data;
}
async function setup(env, g) {
  const path = '/guilds/' + g;
  const existing = await discord(env, path + '/channels');
  await env.DB.prepare('INSERT OR IGNORE INTO rooms(g) VALUES(?)')
    .bind(g)
    .run();
  const saved = await env.DB.prepare('SELECT * FROM rooms WHERE g=?')
    .bind(g)
    .first();
  for (const [key, name] of Object.entries({
    category: 'LUROS',
    chat: 'luros-lệnh',
    stats: 'luros-thống-kê',
    help: 'luros-hỗ-trợ',
  })) {
    if (existing.some((c) => c.id === saved[key])) continue;
    const ch = await discord(
      env,
      path + '/channels',
      'POST',
      key === 'category'
        ? { name, type: 4 }
        : { name, type: 0, parent_id: saved.category },
    );
    saved[key] = ch.id;
    await env.DB.prepare(`UPDATE rooms SET ${key}=? WHERE g=?`)
      .bind(ch.id, g)
      .run();
  }
  const { approximate_member_count: n } = await discord(
    env,
    path + '?with_counts=true',
  );
  await env.DB.prepare('UPDATE rooms SET peak=COALESCE(peak,?) WHERE g=?')
    .bind(Math.floor(n / 100) * 100, g)
    .run();
  return {
    content: `Đã tạo hoặc giữ lại <#${saved.chat}> · <#${saved.stats}> · <#${saved.help}>. Mở /menu để xem lệnh.`,
  };
}
async function run(i, env) {
  const g = i.guild_id,
    u = i.member.user.id,
    name = i.data.name;
  if (name === 'setup') return setup(env, g);
  if (name === 'taoanh')
    return attachment(
      card(
        'THẺ CỘNG ĐỒNG',
        i.data.options[0].value,
        'TẠO BỞI ' + i.member.user.username,
      ),
    );
  if (name === 'phantich') {
    const info = await discord(env, `/guilds/${g}?with_counts=true`);
    return attachment(
      card(
        info.name,
        `${info.approximate_member_count} THÀNH VIÊN`,
        `TRỰC TUYẾN: ${info.approximate_presence_count}   •   SỐ LIỆU ƯỚC TÍNH`,
      ),
    );
  }
  const day = new Date(Date.now() + 25200000).toISOString().slice(0, 10);
  let prefix = '';
  if (name === 'diemdanh') {
    const r = await env.DB.prepare(
      'INSERT INTO users VALUES(?,?,50,?) ON CONFLICT(g,u) DO UPDATE SET coins=coins+50,last=excluded.last WHERE last<>excluded.last',
    )
      .bind(g, u, day)
      .run();
    prefix = r.meta.changes ? 'Đã nhận 50 xu! ' : 'Hôm nay đã nhận thưởng. ';
  }
  const user = await env.DB.prepare('SELECT coins FROM users WHERE g=? AND u=?')
    .bind(g, u)
    .first();
  return { content: prefix + `Số dư: ${user?.coins ?? 0} xu.` };
}
async function finish(i, env) {
  const edit = (body) =>
    discord(
      env,
      `/webhooks/${env.APP_ID}/${i.token}/messages/@original`,
      'PATCH',
      body,
      true,
    );
  try {
    await edit(await run(i, env));
  } catch (e) {
    console.error('Lỗi lệnh', i.data.name, e.name);
    await edit({
      content:
        'Không thực hiện được. Kiểm tra quyền bot, token và liên kết D1.',
    });
  }
}
async function monitor(env) {
  const { results } = await env.DB.prepare(
    'SELECT * FROM rooms WHERE stats IS NOT NULL AND peak IS NOT NULL',
  ).all();
  for (const r of results) {
    try {
      const info = await discord(env, `/guilds/${r.g}?with_counts=true`);
      const next = r.peak + 100;
      if (info.approximate_member_count >= next) {
        await discord(
          env,
          `/channels/${r.stats}/messages`,
          'POST',
          attachment(
            card(
              info.name,
              `MỐC ${next} THÀNH VIÊN`,
              'THEO SỐ LIỆU ƯỚC TÍNH CỦA DISCORD',
            ),
          ),
        );
        await env.DB.prepare('UPDATE rooms SET peak=? WHERE g=?')
          .bind(next, r.g)
          .run();
      }
    } catch (e) {
      console.error('Lỗi kiểm tra mốc', e.name);
    }
  }
}
export default {
  scheduled(_, env, ctx) {
    ctx.waitUntil(monitor(env));
  },
  async fetch(req, env, ctx) {
    if (req.method !== 'POST')
      return new Response('luros • Điểm nhận lệnh Discord');
    const sig = req.headers.get('x-signature-ed25519'),
      ts = req.headers.get('x-signature-timestamp');
    if (
      !/^\d{10}$/.test(ts) ||
      Math.abs(Date.now() / 1000 - Number(ts)) > 300 ||
      !/^[a-fA-F0-9]{128}$/.test(sig) ||
      !/^[a-f\d]{64}$/i.test(env.PUBLIC_KEY)
    )
      return new Response('Unauthorized', { status: 401 });
    const body = await req.text();
    const key = await crypto.subtle.importKey(
      'raw',
      hex(env.PUBLIC_KEY),
      'Ed25519',
      false,
      ['verify'],
    );
    if (
      !(await crypto.subtle.verify(
        'Ed25519',
        key,
        hex(sig),
        new TextEncoder().encode(ts + body),
      ))
    )
      return new Response('Unauthorized', { status: 401 });
    const i = JSON.parse(body);
    if (i.application_id !== env.APP_ID)
      return new Response('Forbidden', { status: 403 });
    if (i.type === 1) {
      ctx.waitUntil(
        install(env).catch((e) =>
          console.error('Không đăng ký được lệnh', e.message),
        ),
      );
      return Response.json({ type: 1 });
    }
    if (
      !i.guild_id ||
      !i.member ||
      i.type !== 2 ||
      !Object.hasOwn(commands, i.data.name)
    )
      return reply('Chỉ dùng lệnh trong máy chủ.');
    const name = i.data.name;
    if (name === 'setup') {
      const p = BigInt(i.member.permissions);
      if (!(p & 8n) && (p & 48n) !== 48n)
        return reply('Cần quyền Quản lý máy chủ và Quản lý kênh.');
    }
    const quick = {
      menu: Object.keys(commands)
        .map((n) => '/' + n + ' — ' + commands[n])
        .join('\n'),
      gio: new Date().toLocaleString('vi-VN', { timeZone: 'Asia/Ho_Chi_Minh' }),
      gioithieu:
        '<https://github.com/vetcuongje-boop> • <https://www.tiktok.com/@lvc38_>',
      tungxu: Math.random() < 0.5 ? 'Sấp' : 'Ngửa',
      xucxac: '🎲 ' + (1 + Math.floor(Math.random() * 6)),
    };
    if (quick[name]) return reply(quick[name]);
    ctx.waitUntil(finish(i, env));
    return Response.json({
      type: 5,
      data: { flags: ['taoanh', 'phantich'].includes(name) ? 0 : 64 },
    });
  },
};
