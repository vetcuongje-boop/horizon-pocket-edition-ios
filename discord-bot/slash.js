import { ChannelType, PermissionFlagsBits as P } from 'discord.js';
export const utility = {
  trogiup: 'Danh sách lệnh',
  gioithieu: 'Liên kết của luros',
  maychu: 'Thông tin máy chủ',
  thanhvien: 'Thông tin thành viên',
  anh: 'Ảnh đại diện',
  dotre: 'Độ trễ',
  thoigian: 'Thời gian hoạt động',
  gio: 'Giờ Việt Nam',
  tungxu: 'Tung đồng xu',
  xucxac: 'Đổ xúc xắc',
  chon: 'Chọn ngẫu nhiên',
  oantuti: 'Chơi oẳn tù tì',
  hoidap: 'Trả lời ngẫu nhiên',
  truyencuoi: 'Kể chuyện cười',
  tinh: 'Máy tính',
  binhchon: 'Tạo bình chọn',
  themviec: 'Thêm việc',
  danhsach: 'Việc của bạn',
  xong: 'Đánh dấu hoàn thành',
  xoaviec: 'Xoá danh sách',
  dianguc: 'Đổi tọa độ sang Địa Ngục',
  thegioi: 'Đổi tọa độ sang thế giới chính',
  chong: 'Tính số chồng vật phẩm',
  horizon: 'Kho mã Horizon',
  quen: 'Xoá lịch sử trò chuyện trong kênh',
};
const hints = {
  xucxac: 'Số mặt, mặc định 6',
  chon: 'Ví dụ: trà | cà phê',
  oantuti: 'kéo, búa hoặc bao',
  hoidap: 'Câu hỏi',
  tinh: 'Ví dụ: 12 * 3',
  binhchon: 'Câu hỏi bình chọn',
  themviec: 'Việc cần làm',
  xong: 'Số thứ tự',
  dianguc: 'X Z',
  thegioi: 'X Z',
  chong: 'Số vật phẩm',
  mua: 'Mã danh hiệu',
  tangqua: 'Số phút và tên quà, ví dụ 30 Cúp vàng',
  taoanh: 'Nội dung thẻ thông báo',
};
export function definition(name, description) {
  const options = [];
  if (hints[name])
    options.push({
      type: 3,
      name: 'noidung',
      description: hints[name],
      required: name !== 'xucxac',
      max_length: name === 'taoanh' ? 60 : 300,
    });
  const mod = ['duoi', 'cam', 'imlang'].includes(name);
  if (mod || ['anh', 'thanhvien'].includes(name))
    options.push({
      type: 6,
      name: 'nguoi',
      description: 'Thành viên',
      required: mod,
    });
  if (name === 'imlang')
    options.push({
      type: 4,
      name: 'phut',
      description: 'Số phút',
      required: true,
      min_value: 1,
      max_value: 1440,
    });
  const permission = {
    setup: P.ManageGuild,
    caidat: P.ManageGuild,
    tangqua: P.ManageGuild,
    cam: P.BanMembers,
    duoi: P.KickMembers,
    imlang: P.ModerateMembers,
  }[name];
  return {
    name,
    description,
    options,
    defaultMemberPermissions: permission ?? null,
  };
}
export function provisioner(db, channels) {
  db.exec(
    'CREATE TABLE IF NOT EXISTS rooms(g TEXT,kind TEXT,id TEXT,PRIMARY KEY(g,kind))',
  );
  for (const { id } of db
    .prepare("SELECT id FROM rooms WHERE kind!='category'")
    .all())
    channels.add(id);
  return async (guild) => {
    const rooms = {};
    for (const [kind, name] of Object.entries({
      category: 'LUROS',
      chat: 'luros-lệnh',
      stats: 'luros-thống-kê',
      help: 'luros-hỗ-trợ',
    })) {
      const saved = db
        .prepare('SELECT id FROM rooms WHERE g=? AND kind=?')
        .get(guild.id, kind);
      const type =
        kind === 'category' ? ChannelType.GuildCategory : ChannelType.GuildText;
      let room = saved && guild.channels.cache.get(saved.id);
      if (!room) {
        room = await guild.channels.create({
          name,
          type,
          parent: rooms.category?.id,
          reason: 'Thiết lập luros theo yêu cầu quản trị viên',
        });
        db.prepare('INSERT OR REPLACE INTO rooms VALUES(?,?,?)').run(
          guild.id,
          kind,
          room.id,
        );
      }
      rooms[kind] = room;
      if (kind !== 'category') channels.add(room.id);
    }
    return rooms;
  };
}
