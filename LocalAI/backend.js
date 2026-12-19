module.exports = { activate(ctx) {
  ctx.ui.onMessage(async method => {
    if (method !== 'status') throw Error('Unknown operation');
    const root = ctx.pluginDir.match(/^(.*\/\.jbroot-[a-f0-9]+)\/var\/mobile\//i);
    for (const bin of ['python3', ...(root ? [root[1]+'/usr/bin/python3'] : []), '/usr/bin/python3']) {
      try {
        const r = await ctx.exec.run(bin,['-I',ctx.pluginDir+'/__main__.py','status'],{timeoutMs:4500});
        if (r.exitCode === 0) return {text:r.stdout.trim()};
        if ((r.stderr||'').includes('Connection refused')) return {text:'Server chưa bật'};
      } catch (_) {}
    }
    return {text:'Không kiểm tra được. Thử lệnh status trong Terminal.'};
  });
}};
