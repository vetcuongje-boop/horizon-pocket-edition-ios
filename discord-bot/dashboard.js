import { createCanvas, GlobalFonts } from '@napi-rs/canvas';
import { createRequire } from 'node:module';
const resolve = createRequire(import.meta.url).resolve;
for (const style of ['', '-Bold'])
  GlobalFonts.registerFromPath(
    resolve(`dejavu-fonts-ttf/ttf/DejaVuSans${style}.ttf`),
    'Luros',
  );
export const day = (now = Date.now()) =>
  new Date(now + 7 * 3600000).toISOString().slice(0, 10);
export const themes = { do: '#ff5365', lam: '#55beff', tim: '#bb94ff' };
export function image({
  title,
  name,
  total,
  rows,
  theme = 'do',
  welcome = false,
  notice,
}) {
  const canvas = createCanvas(1200, welcome ? 360 : 720),
    c = canvas.getContext('2d');
  const red = themes[theme] || themes.do,
    white = '#f7f7fc',
    gray = '#b1b4c7';
  function box(x, y, w, h, color, r = 0) {
    c.fillStyle = color;
    c.beginPath();
    c.roundRect(x, y, w, h, r);
    c.fill();
  }
  function text(str, x, y, size, color = white, bold = false, width = 1090) {
    c.fillStyle = color;
    c.font = `${bold ? 'bold ' : ''}${size}px Luros`;
    c.fillText(String(str), x, y, width);
  }
  box(0, 0, 1200, canvas.height, '#13141b');
  box(0, 0, 1200, 8, red);
  box(54, 49, 12, 16, white);
  box(90, 49, 12, 16, white);
  box(42, 72, 72, 6, red);
  text('luros', 132, 77, 34, white, true);
  text(title, 290, 76, 25, red, true, 850);
  text(name, 52, 151, 44, white, true);
  if (welcome) {
    text(notice ?? 'Chào mừng bạn đến với máy chủ!', 54, 229, 32);
    text(
      notice
        ? 'luros  •  ' + day()
        : `Thành viên thứ ${total.toLocaleString('vi-VN')}`,
      54,
      301,
      26,
      red,
      true,
    );
  } else {
    const sum = (k) => rows.reduce((s, r) => s + r[k], 0),
      join = sum('joins'),
      leave = sum('leaves');
    ['Thành viên', 'Tham gia', 'Rời đi', 'Tăng ròng'].forEach((label, i) => {
      const x = 52 + i * 278;
      box(x, 193, 260, 130, '#21232e', 16);
      text(label, x + 20, 234, 22, gray);
      text(
        [total, join, leave, join - leave][i].toLocaleString('vi-VN'),
        x + 20,
        297,
        42,
        i === 1 ? red : white,
        true,
        222,
      );
    });
    text('Biến động trong 7 ngày', 52, 389, 28, white, true);
    box(788, 369, 18, 18, red, 4);
    text('Tham gia', 818, 386, 21);
    box(976, 369, 18, 18, gray, 4);
    text('Rời đi', 1006, 386, 21);
    const peak = Math.max(1, ...rows.flatMap((r) => [r.joins, r.leaves]));
    box(52, 585, 1096, 2, '#414452');
    rows.forEach((row, i) => {
      const x = 84 + i * 156;
      [row.joins, row.leaves].forEach((n, j) => {
        const h = (n * 136) / peak,
          a = x + j * 47;
        if (h) box(a, 585 - h, 38, h, j ? gray : red, 4);
        text(n, a, 575 - h, 19, white, false, 44);
      });
      text(
        row.date.slice(5).split('-').reverse().join('/'),
        x + 9,
        619,
        21,
        gray,
      );
    });
    text(
      'Giờ Việt Nam  •  Tính cả bot  •  Chỉ ghi nhận lượt vào và rời khi luros trực tuyến',
      52,
      685,
      21,
      gray,
    );
  }
  return canvas.toBuffer('image/png');
}
export function stats(db) {
  db.exec(`CREATE TABLE IF NOT EXISTS traffic(g TEXT,date TEXT,joins INTEGER,leaves INTEGER,PRIMARY KEY(g,date));
 CREATE TABLE IF NOT EXISTS settings(g TEXT PRIMARY KEY,channel TEXT,peak INTEGER,theme TEXT DEFAULT 'do',welcome INTEGER DEFAULT 0,spam INTEGER DEFAULT 0,auto INTEGER DEFAULT 0);`);
  return {
    get: (g) => db.prepare('SELECT * FROM settings WHERE g=?').get(g),
    setup(g, ch, n) {
      db.prepare(
        'INSERT INTO settings(g,channel,peak) VALUES(?,?,?) ON CONFLICT(g) DO UPDATE SET channel=excluded.channel',
      ).run(g, ch, Math.floor(n / 100) * 100);
    },
    record(g, join, now = Date.now()) {
      db.prepare(
        'INSERT INTO traffic VALUES(?,?,?,?) ON CONFLICT(g,date) DO UPDATE SET joins=joins+excluded.joins,leaves=leaves+excluded.leaves',
      ).run(g, day(now), +join, +!join);
      db.prepare('DELETE FROM traffic WHERE g=? AND date<?').run(
        g,
        day(now - 6 * 86400000),
      );
    },
    rows(g, now = Date.now()) {
      const entries = db.prepare('SELECT * FROM traffic WHERE g=?').all(g);
      return Array.from({ length: 7 }, (_, i) => {
        const date = day(now - (6 - i) * 86400000);
        return (
          entries.find((r) => r.date === date) ?? { date, joins: 0, leaves: 0 }
        );
      });
    },
    async publish(g, n, send) {
      for (let next = this.get(g).peak + 100; next <= n; next += 100) {
        await send(next);
        db.prepare('UPDATE settings SET peak=? WHERE g=?').run(next, g);
      }
    },
  };
}
