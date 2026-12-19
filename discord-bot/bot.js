import { community } from './community.js';
import { Client, GatewayIntentBits as I } from 'discord.js';
import { DatabaseSync } from 'node:sqlite';
import { decide, scope, memory } from './core.js';
import { commands } from './commands.js';
const env = process.env;
const gemini = Boolean(env.GEMINI_API_KEY);
const apiKey = env.GEMINI_API_KEY || env.OPENAI_API_KEY;
const endpoint = gemini
  ? 'https://generativelanguage.googleapis.com/v1beta/openai/chat/completions'
  : 'https://api.openai.com/v1/chat/completions';
const messages = env.ENABLE_MESSAGES === 'true';
if (!env.DISCORD_TOKEN) throw Error('Thiếu cấu hình bot');
const channels = new Set(
  (env.CHANNEL_IDS || '')
    .split(',')
    .map((x) => x.trim())
    .filter(Boolean),
);
const client = new Client({
  intents: [
    I.Guilds,
    I.GuildMembers,
    ...(messages ? [I.GuildMessages, I.MessageContent] : []),
  ],
  allowedMentions: { parse: [], repliedUser: false },
});
const db = new DatabaseSync(env.DB_PATH || 'memory.sqlite');
const handleCommunity = community(client, db, channels);
const store = memory(db),
  command = commands(db),
  cooldown = new Set();
store.prune();
setInterval(store.prune, 3600000).unref();
const last = new Map(),
  busy = new Set();
async function handle(m) {
  if (!m.inGuild() || m.author.bot || m.webhookId || !channels.has(m.channelId))
    return;
  if (await handleCommunity(m)) return;
  const id = scope(m),
    channel = m.channelId;
  const direct =
    m.mentions.users.has(client.user.id) ||
    m.mentions.repliedUser?.id === client.user.id;
  const text = m.content
    .replaceAll(new RegExp(`<@!?${client.user.id}>`, 'g'), '')
    .trim()
    .slice(0, 3000);
  if (['!forget', '!quen'].includes(text)) {
    if (busy.has(channel))
      return m.reply('Đợi tao trả lời xong rồi gõ lại !quen nhé.');
    store.forget(id);
    return m.reply('Đã xoá bộ nhớ của mày trong kênh này.');
  }
  if (text.startsWith('!') || (!apiKey && direct)) {
    if (cooldown.has(id)) return;
    cooldown.add(id);
    setTimeout(() => cooldown.delete(id), 2000).unref();
    const result = command(m, text.startsWith('!') ? text : '!help', id);
    if (!result) return;
    const reply = await m.reply(result);
    if (result.startsWith('📊 **Bình chọn:**')) {
      for (const emoji of ['👍', '👎']) await reply.react(emoji);
    }
    return;
  }
  if (!apiKey) return;
  const elapsed = Date.now() - (last.get(channel) || 0);
  if (
    !text ||
    busy.has(channel) ||
    elapsed < 5000 ||
    !decide(text, direct, elapsed, Math.random())
  )
    return;
  busy.add(channel);
  last.set(channel, Date.now());
  try {
    const history = store.read(id);
    const user = { role: 'user', content: text };
    await m.channel.sendTyping();
    const response = await fetch(endpoint, {
      method: 'POST',
      signal: AbortSignal.timeout(30000),
      headers: {
        Authorization: `Bearer ${apiKey}`,
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        model: env.MODEL || (gemini ? 'gemini-2.5-flash-lite' : 'gpt-4.1-mini'),
        ...(gemini
          ? { max_tokens: 500 }
          : { max_completion_tokens: 500, store: false }),
        messages: [
          {
            role: 'system',
            content:
              (env.PERSONA ||
                'Mày là bot AI Discord tên luros, nói tiếng Việt ngắn gọn, thân thiện, xưng tao–mày.') +
              (direct
                ? ''
                : ' Chỉ góp lời nếu thật sự hữu ích, nếu không chỉ ghi SKIP.'),
          },
          ...history,
          user,
        ],
      }),
    });
    if (!response.ok) throw Error(`API ${response.status}`);
    const answer = (await response.json()).choices[0].message.content
      ?.trim()
      .slice(0, 1900);
    if (!answer || answer === 'SKIP') return;
    await m.reply(answer);
    store.save(id, [...history, user, { role: 'assistant', content: answer }]);
  } catch (e) {
    console.error('Yêu cầu thất bại', e.name, e.code ?? '');
    if (direct) await m.reply('Tao chưa trả lời được, thử lại sau nhé.');
  } finally {
    busy.delete(channel);
  }
}
if (messages)
  client.on('messageCreate', (m) =>
    handle(m).catch(() => console.error('Không thể trả lời trên Discord')),
  );
client.once('ready', () => console.log('luros đã trực tuyến'));
await client.login(env.DISCORD_TOKEN);
