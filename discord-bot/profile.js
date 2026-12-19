import {readFileSync} from 'node:fs';
import {REST, Routes} from 'discord.js';

const token = process.env.DISCORD_TOKEN;
if (!token) throw Error('Thiếu DISCORD_TOKEN trong .env');
const api = new REST({version:'10'}).setToken(token);
const image = name => 'data:image/png;base64,' + readFileSync(new URL(`luros-${name}.png`,import.meta.url)).toString('base64');
const description = 'AI thích tám chuyện, mê Minecraft.\nGitHub: https://github.com/vetcuongje-boop\nTikTok: https://www.tiktok.com/@lvc38_';
let step = 'Xác nhận bot';
try {
  const user = await api.get(Routes.user());
  if (user.id !== '1583733711361409066') throw Error('Wrong bot');
  step = 'Avatar và banner';
  await api.patch(Routes.user(), {body:{avatar:image('avatar'),banner:image('banner')}});
  console.log('Đã cập nhật avatar và banner.');
  step = 'Tiểu sử';
  await api.patch('/applications/@me',{body:{description}});
  console.log('Đã cập nhật tiểu sử GitHub và TikTok.');
} catch (err) {
  console.error(step, 'không thành công:', err.code ?? err.status ?? 'kiểm tra token và mạng');
  process.exitCode = 1;
}
