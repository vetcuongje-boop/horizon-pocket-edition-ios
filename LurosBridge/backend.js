const project = "vetcuongje-boop/horizon-pocket-edition-ios";
const version = "0.5.4";
function newer(a, b) {
  const x = a.split(".").map(Number),
    y = b.split(".").map(Number);
  for (let i = 0; i < 3; i++) if (x[i] !== y[i]) return x[i] > y[i];
  return false;
}
module.exports = {
  activate(ctx) {
    ctx.ui.onMessage(async (method, p) => {
      switch (method) {
        case "center": {
          const args = [ctx.pluginDir + "/__main__.py"];
          if (p.op === "tools" || p.op === "backup" || p.op === "info")
            args.push(p.op);
          else if (p.op === "restore" && /^snap-[a-z0-9_]{8}$/.test(p.code))
            args.push("restore", String(p.code));
          else if (
            p.op === "update" &&
            /^\d+\.\d+\.\d+$/.test(p.v) &&
            /^[a-f0-9]{64}$/.test(p.code)
          )
            args.push("update", String(p.v), String(p.code));
          else throw Error("Kiểm tra mã hoặc phiên bản");
          if (!ctx.exec || !ctx.exec.run) throw Error("Không có exec.run");
          const candidates = ["python3"];
          const root = ctx.pluginDir.match(
            /^(.*\/\.jbroot-[a-f0-9]+)\/var\/mobile\//i,
          );
          if (root) candidates.push(root[1] + "/usr/bin/python3");
          candidates.push("/var/jb/usr/bin/python3", "/usr/bin/python3");
          const failures = [];
          let python;
          for (const bin of candidates) {
            try {
              const probe = await ctx.exec.run(
                bin,
                [
                  "-I",
                  "-c",
                  "import sys;print('PY_OK' if __import__('os').path.isfile(sys.argv[1]) else 'NO_SCRIPT')",
                  args[0],
                ],
                { timeoutMs: 3000 },
              );
              if (probe.exitCode === 0 && probe.stdout.trim() === "PY_OK") {
                python = bin;
                break;
              }
              failures.push(
                bin + ": " + (probe.stderr || probe.stdout || probe.exitCode),
              );
            } catch (e) {
              failures.push(bin + ": " + String(e));
            }
          }
          if (!python)
            throw Error("Python / __main__.py: " + failures.join(" | "));
          const r = await ctx.exec.run(python, ["-I", ...args], {
            timeoutMs: 25000,
          });
          if (r.exitCode !== 0)
            throw Error(
              p.op +
                " (" +
                r.exitCode +
                "): " +
                (r.stderr || "Python không chạy"),
            );
          return { text: r.stdout };
        }
        case "history":
          return { rows: ctx.storage.get("runs") || [] };
        case "record": {
          const rows = ctx.storage.get("runs") || [];
          const entry = String(p.entry).slice(0, 220);
          ctx.storage.set("runs", [entry, ...rows].slice(0, 12));
          return { ok: true };
        }
        case "read":
          return { note: ctx.storage.get("note") || "" };
        case "save":
          if (typeof p.note !== "string" || p.note.length > 2000)
            throw Error("Ghi chú không hợp lệ");
          ctx.storage.set("note", p.note);
          return { saved: true };
        case "diagnose":
          return {
            version,
            api: [
              "storage.get",
              "storage.set",
              "http.fetch",
              "ui.onMessage",
              "exec.run",
            ]
              .map((key) => {
                const [group, name] = key.split(".");
                return (
                  key +
                  ": " +
                  (ctx[group] && typeof ctx[group][name] === "function"
                    ? "OK"
                    : "—")
                );
              })
              .join("\n"),
          };
        case "updates": {
          const r = await ctx.http.fetch(
            "https://api.github.com/repos/" +
              project +
              "/releases?per_page=100",
            { headers: { "User-Agent": "Luros-Companion" }, timeoutMs: 12000 },
          );
          if (!r.ok) throw Error("GitHub HTTP " + r.status);
          let best = "";
          for (const row of JSON.parse(r.text)) {
            const m = /^luros-bridge-v(\d+\.\d+\.\d+)$/.exec(row.tag_name);
            if (!row.draft && m && (!best || newer(m[1], best))) best = m[1];
          }
          if (!best) throw Error("Không thấy bản phát hành");
          return { latest: best, update: newer(best, version) };
        }
        default:
          throw Error("Không hỗ trợ");
      }
    });
  },
};
