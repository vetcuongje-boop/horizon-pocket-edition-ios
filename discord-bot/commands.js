import { randomInt } from 'node:crypto';
const aliases = {
  trogiup: 'help',
  gioithieu: 'profile',
  maychu: 'server',
  thanhvien: 'user',
  anh: 'avatar',
  dotre: 'ping',
  thoigian: 'uptime',
  gio: 'time',
  tungxu: 'flip',
  xucxac: 'roll',
  chon: 'pick',
  oantuti: 'rps',
  hoidap: '8ball',
  truyencuoi: 'joke',
  tinh: 'calc',
  binhchon: 'poll',
  themviec: 'todo',
  danhsach: 'list',
  xong: 'done',
  xoaviec: 'clearlist',
  dianguc: 'nether',
  thegioi: 'overworld',
  chong: 'stack',
};
const help = `**luros • Danh sách lệnh**
!menu • Trò chơi, xu, phân tích, quản trị và hỗ trợ
Thông tin: !gioithieu · !maychu · !thanhvien · !anh · !dotre · !thoigian · !gio
Giải trí: !tungxu · !xucxac 100 · !chon cơm | phở · !oantuti kéo · !hoidap câu hỏi · !truyencuoi
Tiện ích: !tinh 12 * 3 · !binhchon câu hỏi · !themviec nội dung · !danhsach · !xong 1
Minecraft: !dianguc X Z · !thegioi X Z · !chong 130 · !horizon
Dữ liệu: !quen (xoá lịch sử chat) · !xoaviec (xoá việc cá nhân)`;
const pick = (items) => items[randomInt(items.length)];
export function commands(db) {
  db.exec(
    'CREATE TABLE IF NOT EXISTS tasks(id INTEGER PRIMARY KEY, owner TEXT, task TEXT)',
  );
  return (m, text, owner) => {
    const [name, ...args] = text.slice(1).trim().split(/\s+/);
    const arg = args.join(' '),
      n = Number(arg);
    const tasks = () =>
      db
        .prepare('SELECT id,task FROM tasks WHERE owner=? ORDER BY id')
        .all(owner);
    const user = m.mentions.users.first() ?? m.author;
    const action = Object.hasOwn(aliases, name.toLowerCase())
      ? aliases[name.toLowerCase()]
      : name.toLowerCase();
    switch (action) {
      case 'help':
      case 'menu':
        return help;
      case 'profile':
        return '**luros** • GitHub: <https://github.com/vetcuongje-boop>\nTikTok: <https://www.tiktok.com/@lvc38_>';
      case 'horizon':
        return 'https://github.com/vetcuongje-boop/horizon-pocket-edition-ios';
      case 'server':
        return `${m.guild.name} • ${m.guild.memberCount} thành viên`;
      case 'user':
        return `${user.username} • ID ${user.id} • Tạo <t:${Math.floor(user.createdTimestamp / 1000)}:D>`;
      case 'avatar':
        return user.displayAvatarURL({ size: 1024 });
      case 'ping':
        return `Độ trễ: ${m.client.ws.ping} ms`;
      case 'uptime':
        return `Đã chạy ${Math.floor(process.uptime() / 60)} phút`;
      case 'time':
        return new Date().toLocaleString('vi-VN', {
          timeZone: 'Asia/Ho_Chi_Minh',
        });
      case 'flip':
        return pick(['Sấp', 'Ngửa']);
      case 'roll':
        return !arg
          ? '🎲 ' + randomInt(1, 7)
          : Number.isInteger(n) && n > 0 && n <= 1e6
            ? '🎲 ' + randomInt(1, n + 1)
            : 'Chọn số nguyên từ 1 đến 1000000.';
      case 'pick': {
        const choices = arg
          .split('|')
          .map((x) => x.trim())
          .filter(Boolean);
        return choices.length >= 2
          ? pick(choices).slice(0, 500)
          : 'Ví dụ: !chon trà | cà phê';
      }
      case '8ball':
        return arg
          ? pick([
              'Có vẻ ổn đấy :))',
              'Không nhé',
              'Hỏi lại sau đi',
              'Chắc chắn rồi!',
            ])
          : 'Hỏi tao gì đi!';
      case 'joke':
        return pick([
          'Creeper không thích tiệc sinh nhật. Nó toàn làm nổ bánh.',
          'Tao đi đào kim cương, thứ duy nhất tao tìm thấy là nút hồi sinh.',
          'Sao lập trình viên ghét rừng? Vì nhiều bug.',
        ]);
      case 'rps': {
        const moves = ['kéo', 'búa', 'bao'],
          i = moves.indexOf(arg.toLowerCase()),
          j = randomInt(3);
        return i < 0
          ? 'Chọn kéo, búa hoặc bao.'
          : `Tao ra ${moves[j]} • ${['Hoà', 'Mày thắng', 'Tao thắng'][(i - j + 3) % 3]}`;
      }
      case 'poll':
        return arg && arg.length <= 300
          ? `📊 **Bình chọn:** ${arg}\n👍 Đồng ý • 👎 Không đồng ý`
          : 'Dùng !binhchon câu hỏi (tối đa 300 ký tự).';
      case 'calc': {
        const match = arg.match(
          /^(-?\d+(?:\.\d+)?)\s*([+*/%-])\s*(-?\d+(?:\.\d+)?)$/,
        );
        if (!match) return 'Ví dụ: !tinh 2 + 3';
        const a = Number(match[1]),
          b = Number(match[3]);
        const result = {
          '+': a + b,
          '-': a - b,
          '*': a * b,
          '/': a / b,
          '%': a % b,
        }[match[2]];
        return Number.isFinite(result)
          ? `= ${result}`
          : 'Phép tính không hợp lệ.';
      }
      case 'nether':
      case 'overworld': {
        if (
          args.length !== 2 ||
          !args.every((x) => Number.isFinite(+x) && Math.abs(+x) <= 3e7)
        )
          return 'Nhập hai tọa độ X Z.';
        const factor = action === 'nether' ? 1 / 8 : 8;
        return 'X Z: ' + args.map((x) => Math.floor(+x * factor)).join(' ');
      }
      case 'stack':
        return Number.isSafeInteger(n) && n >= 0 && arg
          ? `${Math.floor(n / 64)} chồng + ${n % 64} món`
          : 'Nhập số lượng vật phẩm.';
      case 'todo':
        if (!arg || arg.length > 120 || tasks().length >= 10)
          return 'Tối đa 10 việc, mỗi việc 1–120 ký tự.';
        db.prepare('INSERT INTO tasks(owner,task) VALUES(?,?)').run(owner, arg);
        return 'Đã thêm. Xem bằng !danhsach';
      case 'list':
        return (
          tasks()
            .map((t, i) => `${i + 1}. ${t.task}`)
            .join('\n') || 'Danh sách trống.'
        );
      case 'done': {
        const task = tasks()[n - 1];
        if (!task) return 'Chọn số thứ tự trong !danhsach.';
        db.prepare('DELETE FROM tasks WHERE owner=? AND id=?').run(
          owner,
          task.id,
        );
        return '✅ Xong!';
      }
      case 'clearlist':
        db.prepare('DELETE FROM tasks WHERE owner=?').run(owner);
        return 'Đã xoá danh sách.';
      default:
        return null;
    }
  };
}
