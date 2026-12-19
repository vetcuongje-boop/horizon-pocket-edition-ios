import { utility, definition, provisioner } from './slash.js';
import { commands } from './commands.js';
import { memory } from './core.js';
import { randomInt } from 'node:crypto';
import {
  PermissionFlagsBits as P,
  ChannelType,
  ActivityType,
} from 'discord.js';
import { stats, image, day, themes } from './dashboard.js';
const row = (...buttons) => [
  {
    type: 1,
    components: buttons.map(([custom_id, label]) => ({
      type: 2,
      custom_id,
      label,
      style: 2,
    })),
  },
];
const menu = {
  content: `**luros • Trung tâm cộng đồng**
📈 /phantich · /hoso · /xephang
🪙 /diemdanh · /cauca · /daomo · /cuahang · /mua 1
🎁 /hotro · /dong · /trogiup
🛠 Quản trị: /caidat · /tangqua 30 Tên quà · /duoi @người · /cam @người · /imlang @người 10`,
  components: row(
    ['phantich', 'Phân tích'],
    ['hoso', 'Hồ sơ'],
    ['diemdanh', 'Điểm danh'],
    ['xephang', 'Xếp hạng'],
    ['hotro', 'Hỗ trợ'],
  ),
};
const fail = (e) => console.error('Lỗi luros:', e.code ?? e.name);
export function community(client, db, channels) {
  const restricted = channels.size > 0;
  const provision = provisioner(db, channels),
    basic = commands(db),
    history = memory(db);
  const report = stats(db),
    locks = new Set(),
    recent = new Map();
  db.exec(`CREATE TABLE IF NOT EXISTS players(g TEXT,u TEXT,xp INTEGER DEFAULT 0,coins INTEGER DEFAULT 0,daily TEXT,played INTEGER DEFAULT 0,earned INTEGER DEFAULT 0,badge TEXT DEFAULT '',PRIMARY KEY(g,u));
 CREATE TABLE IF NOT EXISTS draws(id TEXT PRIMARY KEY,g TEXT,ch TEXT,prize TEXT,ends INTEGER,winner TEXT);
 CREATE TABLE IF NOT EXISTS entries(id TEXT,u TEXT,PRIMARY KEY(id,u));
 CREATE TABLE IF NOT EXISTS tickets(g TEXT,u TEXT,ch TEXT UNIQUE,PRIMARY KEY(g,u));`);
  const sendImage = (guild, title, extra = {}) => ({
    files: [
      {
        attachment: image({
          title,
          name: guild.name,
          total: guild.memberCount,
          rows: report.rows(guild.id),
          theme: report.get(guild.id)?.theme,
          ...extra,
        }),
        name: 'luros.png',
      },
    ],
  });
  async function milestones(guild) {
    const g = guild.id,
      cfg = report.get(g);
    if (!cfg || locks.has(g) || !channels.has(cfg.channel)) return;
    const ch = guild.channels.cache.get(cfg.channel);
    if (!ch) return;
    locks.add(g);
    try {
      await report.publish(g, guild.memberCount, (n) =>
        ch.send(sendImage(guild, `MỐC ${n} THÀNH VIÊN`)),
      );
    } finally {
      locks.delete(g);
    }
  }
  for (const event of ['guildMemberAdd', 'guildMemberRemove'])
    client.on(event, (member) => {
      const guild = member.guild,
        cfg = report.get(guild.id);
      if (!cfg || !channels.has(cfg.channel)) return;
      const join = event === 'guildMemberAdd';
      report.record(guild.id, join);
      if (join) {
        milestones(guild).catch(fail);
        if (cfg.welcome)
          guild.channels.cache
            .get(cfg.channel)
            ?.send(
              sendImage(guild, 'THÀNH VIÊN MỚI', {
                welcome: true,
                name: member.displayName,
              }),
            )
            .catch(fail);
      }
    });
  if (!restricted)
    for (const { channel } of db.prepare('SELECT channel FROM settings').all())
      channels.add(channel);
  const setup = (cfg) => ({
    content: `**Cài đặt máy chủ** • <#${cfg.channel}>\nMốc kế tiếp: ${cfg.peak + 100} thành viên. Nhấn để bật/tắt hoặc đổi màu ảnh.`,
    components: row(
      ...[
        ['welcome', 'Chào mừng'],
        ['spam', 'Chống spam'],
        ['auto', 'Tự trả lời'],
      ]
        .filter(
          ([k]) => k === 'welcome' || process.env.ENABLE_MESSAGES === 'true',
        )
        .map(([k, v]) => ['set:' + k, `${v}: ${cfg[k] ? 'Bật' : 'Tắt'}`]),
      ['theme', 'Màu: ' + { do: 'Đỏ', lam: 'Lam', tim: 'Tím' }[cfg.theme]],
    ),
  });
  async function execute(ctx, cmd, arg, send) {
    const guild = ctx.guild,
      g = guild.id,
      ch = ctx.channel,
      u = (ctx.user ?? ctx.author).id,
      now = Date.now(),
      cfg = report.get(g);
    const admin = ctx.member.permissions.has(P.ManageGuild),
      key = g + ':' + u;
    if (cmd === 'setup' || cmd === 'confirm-setup') {
      if (!admin || !ctx.member.permissions.has(P.ManageChannels))
        return send('Cần quyền Quản lý máy chủ và Quản lý kênh.');
      if (cmd === 'setup')
        return send({
          content:
            'Tạo danh mục LUROS và 3 kênh công khai: lệnh, thống kê, hỗ trợ. Chuyển báo cáo sang kênh thống kê. Không xoá kênh cũ.',
          components: row(['confirm-setup', 'Xác nhận tạo kênh']),
        });
      if (!guild.members.me.permissions.has(P.ManageChannels))
        return send('Hãy cấp cho luros quyền Quản lý kênh.');
      const lock = 'setup:' + g;
      if (locks.has(lock)) return send('Đang tạo kênh.');
      locks.add(lock);
      try {
        const rooms = await provision(guild);
        report.setup(g, rooms.stats.id, guild.memberCount);
        await send(
          `Đã thiết lập <#${rooms.chat.id}>, <#${rooms.stats.id}>, <#${rooms.help.id}>. Dùng /menu để bắt đầu.`,
        );
      } finally {
        locks.delete(lock);
      }
      return;
    }
    if (cmd === 'taoanh')
      return send(
        sendImage(guild, 'THẺ CỘNG ĐỒNG', {
          welcome: true,
          name: arg,
          notice: guild.name + ' • ' + ctx.user.username,
        }),
      );
    if (cmd === 'menu') return send(menu);
    if (cmd === 'caidat' || cmd.startsWith('set:')) {
      if (!admin) return send('Cần quyền Quản lý máy chủ.');
      if (cmd === 'caidat') {
        channels.add(ch.id);
        report.setup(g, ch.id, guild.memberCount);
        await send(setup(report.get(g)));
        return milestones(guild);
      }
      const k = cmd.slice(4);
      if (!cfg) return send('Dùng /caidat trước.');
      if (k === 'theme') {
        const keys = Object.keys(themes);
        db.prepare('UPDATE settings SET theme=? WHERE g=?').run(
          keys[(keys.indexOf(cfg.theme) + 1) % keys.length],
          g,
        );
      } else if (['welcome', 'spam', 'auto'].includes(k))
        db.prepare(`UPDATE settings SET ${k}=1-${k} WHERE g=?`).run(g);
      return send(setup(report.get(g)));
    }
    if (cmd === 'phantich')
      return send(
        sendImage(
          guild,
          cfg ? 'PHÂN TÍCH THÀNH VIÊN' : 'CHƯA BẬT THEO DÕI • DÙNG /caidat',
        ),
      );
    if (['cam', 'duoi', 'imlang'].includes(cmd)) {
      const [perm, method] = {
        cam: [P.BanMembers, 'bannable'],
        duoi: [P.KickMembers, 'kickable'],
        imlang: [P.ModerateMembers, 'moderatable'],
      }[cmd];
      const target =
        ctx.options?.getMember('nguoi') ?? ctx.mentions?.members.first();
      if (
        !target ||
        !ctx.member.permissions.has(perm) ||
        !target[method] ||
        target.id === u ||
        target.id === guild.ownerId ||
        (u !== guild.ownerId &&
          ctx.member.roles.highest.comparePositionTo(target.roles.highest) <= 0)
      )
        return send('Kiểm tra người được nhắc, quyền và thứ tự vai trò.');
      const reason = `Yêu cầu bởi ${u}`;
      if (cmd === 'imlang') {
        const mins = Number(arg.split(/\s+/)[1]);
        if (!Number.isInteger(mins) || mins < 1 || mins > 1440)
          return send('Thời hạn: 1–1440 phút.');
        await target.timeout(mins * 60000, reason);
      } else if (cmd === 'cam') await target.ban({ reason });
      else await target.kick(reason);
      return send('Đã xử lý yêu cầu quản trị.');
    }
    if (cmd === 'hotro') {
      const old = db
        .prepare('SELECT ch FROM tickets WHERE g=? AND u=?')
        .get(g, u);
      if (old && guild.channels.cache.has(old.ch))
        return send(`Phiếu hiện tại: <#${old.ch}>`);
      if (locks.has(key)) return send('Đang tạo phiếu.');
      locks.add(key);
      try {
        const ticket = await guild.channels.create({
          name: `ho-tro-${u}`,
          type: ChannelType.GuildText,
          permissionOverwrites: [
            { id: g, deny: [P.ViewChannel] },
            ...[u, client.user.id].map((id) => ({
              id,
              allow: [P.ViewChannel, P.SendMessages, P.ReadMessageHistory],
            })),
          ],
        });
        db.prepare('INSERT OR REPLACE INTO tickets VALUES(?,?,?)').run(
          g,
          u,
          ticket.id,
        );
        await ticket.send({
          content:
            'Hãy mô tả vấn đề để quản trị viên hỗ trợ. Đóng phiếu sẽ xoá kênh.',
          components: row(['dong', 'Đóng và xoá kênh']),
        });
        return send(`Đã tạo <#${ticket.id}>`);
      } finally {
        locks.delete(key);
      }
    }
    if (cmd === 'dong') {
      const t = db
        .prepare('SELECT u FROM tickets WHERE g=? AND ch=?')
        .get(g, ch.id);
      if (!t || (!admin && u !== t.u)) return send('Không thể đóng phiếu này.');
      await send('Đang đóng phiếu.');
      await ch.delete();
      db.prepare('DELETE FROM tickets WHERE ch=?').run(ch.id);
      return;
    }
    if (cmd === 'tangqua') {
      const [minutes, ...rest] = arg.split(/\s+/),
        prize = rest.join(' ');
      if (
        !admin ||
        !/^\d+$/.test(minutes) ||
        minutes < 1 ||
        minutes > 10080 ||
        !prize ||
        prize.length > 120
      )
        return send('Quản trị viên: /tangqua 30 Tên quà (1–10080 phút)');
      const ends = now + minutes * 60000;
      const msg = await send({
        content: `🎁 ${prize} • Kết thúc <t:${Math.floor(ends / 1000)}:R>`,
        components: row(['join', 'Tham gia bốc thăm']),
      });
      db.prepare('INSERT INTO draws VALUES(?,?,?,?,?,NULL)').run(
        msg.id,
        g,
        ch.id,
        prize,
        ends,
      );
      return;
    }
    if (cmd === 'join') {
      const id = ctx.message.id;
      if (!db.prepare('SELECT 1 FROM draws WHERE id=? AND ends>?').get(id, now))
        return send('Đã kết thúc.');
      return send(
        db.prepare('INSERT OR IGNORE INTO entries VALUES(?,?)').run(id, u)
          .changes
          ? 'Đã tham gia!'
          : 'Bạn đã tham gia rồi.',
      );
    }
    const player = () =>
      db.prepare('SELECT * FROM players WHERE g=? AND u=?').get(g, u);
    db.prepare('INSERT OR IGNORE INTO players(g,u) VALUES(?,?)').run(g, u);
    const p = player();
    if (cmd === 'hoso')
      return send(
        `${p.badge || 'Tân binh'} • Cấp ${1 + Math.floor(p.xp / 100)} • ${p.xp} điểm kinh nghiệm • ${p.coins} xu`,
      );
    if (cmd === 'xephang')
      return send(
        '**Top 10 theo kinh nghiệm**\n' +
          db
            .prepare(
              'SELECT u,xp FROM players WHERE g=? ORDER BY xp DESC,u LIMIT 10',
            )
            .all(g)
            .map((r, i) => `${i + 1}. <@${r.u}> • ${r.xp} điểm`)
            .join('\n'),
      );
    if (cmd === 'diemdanh') {
      if (p.daily === day()) return send('Hôm nay bạn đã nhận thưởng.');
      db.prepare(
        'UPDATE players SET daily=?,coins=coins+50,xp=xp+10 WHERE g=? AND u=?',
      ).run(day(), g, u);
      return send('Điểm danh thành công! +50 xu, +10 kinh nghiệm.');
    }
    const badges = ['Thợ săn', 'Đại gia', 'Huyền thoại'];
    if (cmd === 'cuahang')
      return send(
        'Danh hiệu thay thế danh hiệu đang đeo:\n' +
          badges
            .map((s, i) => `${i + 1}. ${s} • ${(i + 1) * 100} xu`)
            .join('\n') +
          '\nGõ /mua 1 để mua.',
      );
    if (cmd === 'mua') {
      const badge = badges[Number(arg) - 1],
        cost = Number(arg) * 100;
      if (!badge || p.coins < cost || p.badge === badge)
        return send('Kiểm tra lại mã, danh hiệu và số dư.');
      db.prepare(
        'UPDATE players SET coins=coins-?,badge=? WHERE g=? AND u=?',
      ).run(cost, badge, g, u);
      return send('Đã trang bị: ' + badge);
    }
    if (cmd === 'daomo' || cmd === 'cauca') {
      if (now - p.played < 30000)
        return send('Đợi 30 giây giữa hai lượt chơi.');
      const i = randomInt(3),
        reward = [4, 8, 15][i],
        item = (
          cmd === 'daomo'
            ? ['than', 'sắt', 'kim cương']
            : ['cá tuyết', 'cá hồi', 'cá nóc']
        )[i];
      db.prepare(
        'UPDATE players SET played=?,coins=coins+?,xp=xp+5 WHERE g=? AND u=?',
      ).run(now, reward, g, u);
      return send(`Thu được ${item}! +${reward} xu, +5 kinh nghiệm.`);
    }
  }
  const slash = {
    menu: 'Mở trung tâm cộng đồng',
    phantich: 'Xem biểu đồ thành viên',
    caidat: 'Đặt kênh báo cáo và tuỳ chỉnh máy chủ',
    hoso: 'Xem hồ sơ',
    diemdanh: 'Nhận thưởng mỗi ngày',
    xephang: 'Xem bảng xếp hạng',
    hotro: 'Mở phiếu hỗ trợ',
    cauca: 'Câu cá',
    daomo: 'Đào khoáng sản',
    cuahang: 'Xem danh hiệu',
  };
  const all = {
    ...slash,
    ...utility,
    setup: 'Tự tạo kênh luros',
    taoanh: 'Tạo thẻ PNG từ văn bản',
    mua: 'Mua danh hiệu',
    dong: 'Đóng phiếu hỗ trợ',
    duoi: 'Đuổi thành viên',
    cam: 'Cấm thành viên',
    imlang: 'Tạm tắt tiếng',
    tangqua: 'Tổ chức bốc thăm',
  };
  const supported = new Set([
    ...Object.keys(slash),
    'cam',
    'duoi',
    'imlang',
    'mua',
    'tangqua',
    'dong',
  ]);
  function throttle(id) {
    if (locks.has(id)) return true;
    locks.add(id);
    setTimeout(() => locks.delete(id), 2000).unref();
    return false;
  }
  client.on('interactionCreate', async (i) => {
    if (!i.inCachedGuild() || (!i.isButton() && !i.isChatInputCommand()))
      return;
    const cmd = i.isButton() ? i.customId : i.commandName;
    if (
      restricted &&
      !channels.has(i.channelId) &&
      !['dong', 'setup', 'confirm-setup'].includes(cmd)
    )
      return i
        .reply({ content: 'Kênh này chưa bật luros.', ephemeral: true })
        .catch(fail);
    try {
      if (cmd !== 'confirm-setup' && throttle(i.user.id))
        return await i.reply({
          content: 'Vui lòng đợi 2 giây.',
          ephemeral: true,
        });
      await i.deferReply({
        ephemeral: ![
          'menu',
          'phantich',
          'xephang',
          'taoanh',
          'binhchon',
          'tangqua',
        ].includes(cmd),
      });
      const arg = i.options?.getString('noidung') ?? '';
      if (Object.hasOwn(utility, cmd)) {
        const owner = [i.guildId, i.channelId, i.user.id].join(':');
        if (cmd === 'quen') {
          history.forget(owner);
          return await i.editReply('Đã xoá lịch sử trò chuyện.');
        }
        const value = basic(
          {
            guild: i.guild,
            client,
            author: i.user,
            mentions: { users: { first: () => i.options.getUser('nguoi') } },
          },
          '!' + cmd + ' ' + arg,
          owner,
        );
        const message = await i.editReply(value.replace(/!(?=[a-z])/g, '/'));
        if (cmd === 'binhchon' && value.startsWith('📊'))
          for (const emoji of ['👍', '👎']) await message.react(emoji);
        return;
      }
      await execute(
        i,
        cmd,
        cmd === 'imlang' ? 'user ' + i.options.getInteger('phut') : arg,
        (value) => i.editReply(value),
      );
    } catch (e) {
      fail(e);
      if (i.deferred)
        await i
          .editReply('Không thể thực hiện. Kiểm tra quyền của bot.')
          .catch(fail);
    }
  });
  async function settle() {
    if (locks.has('draws')) return;
    locks.add('draws');
    try {
      for (const d of db
        .prepare('SELECT * FROM draws WHERE ends<=?')
        .all(Date.now())) {
        const ch = client.channels.cache.get(d.ch);
        if (!ch || (restricted && !channels.has(d.ch))) continue;
        const winner =
          d.winner ??
          db
            .prepare(
              'SELECT u FROM entries WHERE id=? ORDER BY random() LIMIT 1',
            )
            .get(d.id)?.u ??
          '';
        db.prepare('UPDATE draws SET winner=? WHERE id=?').run(winner, d.id);
        try {
          await ch.messages.edit(d.id, {
            content: `🎁 ${d.prize} • ${winner ? `Người thắng: <@${winner}>` : 'Không có người tham gia.'}`,
            components: [],
          });
        } catch (e) {
          if (e.code !== 10008) {
            fail(e);
            continue;
          }
        }
        db.prepare('DELETE FROM entries WHERE id=?').run(d.id);
        db.prepare('DELETE FROM draws WHERE id=?').run(d.id);
      }
    } finally {
      locks.delete('draws');
    }
  }
  async function register(guild) {
    if (restricted && !guild.channels.cache.some((ch) => channels.has(ch.id)))
      return;
    await milestones(guild).catch(fail);
    const existing = await guild.commands.fetch();
    for (const [name, description] of Object.entries(all))
      if (!existing.some((c) => c.name === name))
        await guild.commands.create(definition(name, description)).catch(fail);
  }
  client.on('guildCreate', (g) => register(g).catch(fail));
  client.once('ready', () => {
    for (const g of client.guilds.cache.values()) register(g).catch(fail);
    let index = 0;
    const rotate = () =>
      client.user.setActivity(
        ['/trogiup', 'Cộng đồng luros', 'Horizon Rust'][index++ % 3],
        { type: ActivityType.Watching },
      );
    rotate();
    setInterval(rotate, 120000).unref();
    settle().catch(fail);
    setInterval(() => {
      settle().catch(fail);
      for (const g of client.guilds.cache.values()) milestones(g).catch(fail);
    }, 60000).unref();
  });
  return async (m) => {
    const g = m.guildId,
      u = m.author.id,
      cfg = report.get(g),
      key = g + ':' + u,
      now = Date.now();
    if (cfg?.spam && !m.member.permissions.has(P.ManageMessages)) {
      let bucket = recent.get(key);
      if (!bucket) {
        bucket = { count: 0 };
        recent.set(key, bucket);
        setTimeout(() => recent.delete(key), 5000).unref();
      }
      if (++bucket.count > 5) {
        if (m.deletable) await m.delete();
        return true;
      }
    }
    if (!m.content.startsWith('!')) {
      if (m.content.trim().length >= 4)
        db.prepare(
          `INSERT INTO players(g,u,xp,earned) VALUES(?,?,2,?) ON CONFLICT(g,u) DO UPDATE SET xp=xp+2,earned=excluded.earned WHERE earned<=?`,
        ).run(g, u, now, now - 60000);
      if (
        cfg?.auto &&
        /^(xin chào|chào luros|hello luros)[!. ]*$/iu.test(m.content) &&
        !throttle(m.channelId)
      ) {
        await m.reply('Chào bạn! Gõ /trogiup để xem các lệnh nhé.');
        return true;
      }
      return false;
    }
    const [cmd] = m.content.slice(1).trim().toLowerCase().split(/\s+/);
    if (!supported.has(cmd)) return false;
    if (!throttle(u))
      await execute(
        m,
        cmd,
        m.content.trim().split(/\s+/).slice(1).join(' '),
        (value) => m.reply(value),
      );
    return true;
  };
}
