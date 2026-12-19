export function decide(text, direct, elapsed, random) {
  if (direct) return true;
  return elapsed >= 90000 && random < 0.3 && /\?|ai biết|giúp|lỗi|help/iu.test(text);
}
export function scope(m) {
  return [m.guildId,m.channelId,m.author.id].join(':');
}
export function memory(db) {
  db.exec('CREATE TABLE IF NOT EXISTS chats(id TEXT PRIMARY KEY, data TEXT, expires INTEGER)');
  return {
    prune: () => db.prepare('DELETE FROM chats WHERE expires <= ?').run(Date.now()),
    read: id => JSON.parse(db.prepare('SELECT data FROM chats WHERE id=? AND expires>?').get(id,Date.now())?.data ?? '[]'),
    save: (id,data) => db.prepare('INSERT OR REPLACE INTO chats VALUES(?,?,?)').run(id,JSON.stringify(data.slice(-16)),Date.now()+30*86400000),
    forget: id => db.prepare('DELETE FROM chats WHERE id=?').run(id)
  };
}
