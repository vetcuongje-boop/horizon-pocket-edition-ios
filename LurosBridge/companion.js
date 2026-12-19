(function () {
  const $ = (id) => document.getElementById(id);
  const invoke = (method, payload = {}) => window.luros.invoke(method, payload);
  const tasks = {
    diagnose: "Kiểm tra API Luros",
    updates: "Kiểm tra phiên bản qua GitHub",
    report: "Lọc log đang chọn trên máy",
  };
  let pending = null;
  function preview() {
    pending = null;
    $("execute").disabled = true;
    try {
      const obj = JSON.parse($("task").value);
      if (
        !obj ||
        Object.keys(obj).length !== 1 ||
        typeof obj.action !== "string" ||
        !Object.prototype.hasOwnProperty.call(tasks, obj.action)
      )
        throw Error();
      pending = obj.action;
      $("result").textContent =
        tasks[pending] +
        (pending === "updates"
          ? " · Chỉ gửi yêu cầu đọc danh sách release, không gửi log."
          : " · Ngoại tuyến");
      $("execute").disabled = false;
    } catch (e) {
      $("result").textContent =
        "Chỉ nhận JSON có một trường action: diagnose, updates hoặc report.";
    }
  }
  $("task").oninput = preview;
  for (const key of Object.keys(tasks))
    $(key).onclick = () => {
      $("task").value = JSON.stringify({ action: key });
      preview();
    };
  $("execute").onclick = async () => {
    const key = pending;
    if (!key) return;
    pending = null;
    $("execute").disabled = true;
    $("result").textContent = "Đang kiểm tra…";
    try {
      if (key === "report") {
        if (!$("raw").value) throw Error("Chọn log ở mục Starling trước.");
        run();
        $("logs").open = true;
        $("result").textContent = "Xem báo cáo bên dưới.";
        return;
      }
      const r = await invoke(key);
      $("result").textContent =
        key === "diagnose"
          ? "Bridge " + r.version + "\n" + r.api
          : (r.update ? "Có bản mới: " : "Chưa thấy bản mới hơn. GitHub: ") +
            r.latest +
            "\nhttps://github.com/vetcuongje-boop/horizon-pocket-edition-ios/releases/tag/luros-bridge-v" +
            r.latest;
    } catch (e) {
      $("result").textContent = String(e);
    }
  };
  $("save").onclick = async () => {
    try {
      await invoke("save", { note: $("note").value });
      $("info").textContent = "Đã lưu trên máy.";
    } catch (e) {
      $("info").textContent = String(e);
    }
  };
  Promise.resolve()
    .then(() => invoke("read"))
    .then((r) => {
      if (!$("note").value) $("note").value = r.note;
    })
    .catch((e) => ($("info").textContent = String(e)));
  $("web").onclick = () => {
    $("address").select();
    $("address").setSelectionRange(0, 100);
    try {
      document.execCommand("copy");
    } catch (e) {}
  };
  preview();
})();
(() => {
  const $ = (id) => document.getElementById(id),
    invoke = (k, p = {}) => window.luros.invoke(k, p);
  const names = [
    "Chẩn đoán",
    "Thiết bị",
    "Cập nhật",
    "Tóm tắt log",
    "Sao lưu",
    "Công cụ",
  ];
  const labels = [
    "Kiểm tra API Luros",
    "Liệt kê plugin, bản sao và dung lượng trống",
    "Chỉ đọc phiên bản từ GitHub · có mạng",
    "Lọc log đã chọn trong mục Starling",
    "Tạo bản sao Companion trên máy",
    "Đọc PATH, gói dpkg và thư mục toolchain, không chạy compiler",
  ];
  const input = $("request"),
    start = $("start"),
    halt = $("halt");
  let stop = false,
    queue = [];
  const feed = $("feed"),
    thread = $("thread"),
    mode = $("mode"),
    skills = $("skills");
  let busy = false,
    chat = "";
  function bottom() {
    feed.scrollTop = feed.scrollHeight;
  }
  function line(text, kind = "answer", tag = "div", parent = thread) {
    const node = document.createElement(tag);
    node.className = kind;
    node.textContent = text;
    parent.appendChild(node);
    bottom();
    return node;
  }
  function reset() {
    queue = [];
    chat = "";
    start.disabled = true;
  }
  function fill(s) {
    reset();
    input.value = s;
    skills.hidden = true;
    input.focus();
  }
  const tabs = [];
  let active = { title: "Phiên mới", nodes: [] };
  tabs.push(active);
  function switchTab(tab) {
    if (tab !== active) {
      active.nodes = Array.from(thread.childNodes);
      active.draft = input.value;
      active.mode = mode.value;
      thread.textContent = "";
      active = tab;
      for (const node of tab.nodes) thread.appendChild(node);
      mode.value = tab.mode || "local";
      mode.onchange();
      input.value = tab.draft || "";
      input.style.height = "";
      $("welcome").hidden = !!thread.childNodes.length;
      $("topicTitle").textContent = tab.title;
      bottom();
    }
    $("drawer").hidden = true;
  }
  function drawer(page) {
    input.blur();
    skills.hidden = true;
    const chats = page === "chats";
    $("sessions").hidden = $("past").hidden = !chats;
    for (const d of $("drawer").querySelectorAll("details:not(#past)"))
      d.hidden = chats;
    $("sessionList").textContent = "";
    if (chats)
      for (const tab of tabs) {
        const b = document.createElement("button");
        b.className = "session";
        b.textContent = (tab === active ? "● " : "") + tab.title;
        b.onclick = () => switchTab(tab);
        $("sessionList").appendChild(b);
      }
    $("drawer").hidden = false;
    $("drawer").scrollTop = 0;
  }
  $("toggle").onclick = () => {
    input.blur();
    skills.hidden = !skills.hidden;
  };
  $("menu").onclick = () => drawer("chats");
  $("more").onclick = () => drawer("tools");
  $("close").onclick = () => {
    $("drawer").hidden = true;
  };
  $("fresh").onclick = () => {
    if (busy) return;
    if (!thread.childNodes.length && !input.value) {
      input.focus();
      return;
    }
    if (tabs.length >= 8) {
      $("hint").textContent = "Đủ 8 phiên";
      return;
    }
    const tab = { title: "Phiên mới", nodes: [] };
    tabs.unshift(tab);
    switchTab(tab);
    input.focus();
  };
  function copyResult(box, text) {
    const b = document.createElement("button");
    b.className = "copy";
    b.textContent = "Sao chép";
    box.appendChild(b);
    b.onclick = () => {
      const area = document.createElement("textarea");
      area.readOnly = true;
      area.value = text;
      box.appendChild(area);
      area.focus();
      area.select();
      area.setSelectionRange(0, text.length);
      let ok = false;
      try {
        ok = document.execCommand("copy");
      } catch (e) {}
      if (ok) {
        area.remove();
        b.textContent = "✓ Đã sao chép";
        setTimeout(() => (b.textContent = "Sao chép"), 1600);
      } else {
        area.onblur = () => area.remove();
        b.textContent = "Nhấn giữ văn bản để sao chép";
      }
    };
  }
  mode.onchange = () => {
    reset();
    skills.hidden = true;
    const ai = mode.value === "chat";
    $("hint").textContent = ai
      ? "Tốn hạn mức AI"
      : mode.value === "plan"
        ? "Chỉ lập kế hoạch"
        : "Local";

    input.placeholder = ai
      ? "Tin nhắn gửi cho AI Luros…"
      : "Giao việc hoặc gõ / để mở lệnh…";
  };
  for (const b of $("welcome").querySelectorAll("button"))
    b.onclick = () => fill(b.textContent.slice(2));
  names.forEach((n) => {
    const b = document.createElement("button");
    b.textContent = n;
    b.onclick = () =>
      fill(
        input.value.trim() && input.value.trim() !== "/"
          ? input.value + " + " + n
          : n,
      );
    skills.appendChild(b);
  });
  input.oninput = () => {
    reset();
    skills.hidden = input.value.trim() !== "/";
    input.style.height = "auto";
    input.style.height = Math.min(120, input.scrollHeight + 4) + "px";
  };
  input.onkeydown = (e) => {
    if (e.key === "Enter" && !e.shiftKey && !e.isComposing) {
      e.preventDefault();
      $("plan").click();
    }
  };
  const norm = (s) =>
    s
      .trim()
      .toLowerCase()
      .normalize("NFD")
      .replace(/[\u0300-\u036f]/g, "")
      .replace(/đ/g, "d");
  const send = $("plan");
  let touchedAt = 0;
  send.addEventListener(
    "touchend",
    (e) => {
      const t = e.changedTouches[0];
      if (!t || document.elementFromPoint(t.clientX, t.clientY) !== send)
        return;
      e.preventDefault();
      touchedAt = Date.now();
      submit();
    },
    { passive: false },
  );
  send.onclick = (e) => {
    if (!e.detail || Date.now() - touchedAt > 600) submit();
  };
  input.addEventListener("beforeinput", (e) => {
    if (
      e.inputType === "insertLineBreak" &&
      !e.isComposing &&
      !e.data &&
      e.cancelable &&
      input.value.trim()
    ) {
      e.preventDefault();
      submit();
    }
  });
  function submit() {
    try {
      buildPlan();
    } catch (e) {
      $("hint").textContent = "Lỗi gửi: " + String(e);
    }
  }
  $("hint").textContent = "Local · 0.5.4";
  function buildPlan() {
    if (busy) return;
    const text = input.value.trim();
    if (!text || text === "/") {
      skills.hidden = false;
      return;
    }
    input.blur();
    reset();
    $("welcome").hidden = true;
    skills.hidden = true;
    if (!thread.childNodes.length) {
      active.title = text.slice(0, 38);
      $("topicTitle").textContent = active.title;
    }
    line(text, "bubble");
    input.value = "";
    input.style.height = "";
    if (mode.value === "chat") {
      chat = text;
      line(
        "Gửi nguyên tin nhắn cho AI Luros, không phải Arena Web. Có thể tốn hạn mức và gọi công cụ theo quyền Luros.",
      );
      start.textContent = "Xác nhận gửi sang Luros";
      start.disabled = false;
      return;
    }
    const aliases = [
      ["kiem tra luros", "chan doan luros"],
      [
        "kiem tra may",
        "kiem tra dien thoai",
        "kiem tra thiet bi",
        "may con bao nhieu dung luong",
        "liet ke plugin",
        "liet ke plugin da cai",
        "kiem tra dung luong",
      ],
      ["kiem tra cap nhat", "tim ban moi", "kiem tra ban cap nhat"],
      ["phan tich log", "phan tich log starling", "tom tat log starling"],
      ["sao luu companion", "tao ban sao luu"],
      ["kiem tra cong cu lap trinh", "kiem tra cong cu", "kiem tra toolchain"],
    ];
    const parts = norm(text)
      .replace(/\b(toi|minh)\b/g, " ")
      .replace(/\s+/g, " ")
      .replace(/[.?!]+$/, "")
      .split(/\s*(?:[+,;]|\bsau do\b|\broi\b|\bva\b)\s*/);
    const ids = parts.map((part) => {
      const key = part
        .trim()
        .replace(/ tao$/, "")
        .replace("may tao con", "may con")
        .replace(/^(hay |giup )/, "")
        .replace(/ (giup|nhe)$/, "")
        .trim();
      return names.findIndex(
        (n, i) => norm(n) === key || aliases[i].includes(key),
      );
    });
    if (ids.includes(-1) || new Set(ids).size !== ids.length) {
      line(
        "Chưa hiểu hoặc trùng lệnh. Chọn kỹ năng bên dưới hoặc chuyển sang Chat Luros.",
      );
      skills.hidden = false;
      return;
    }
    line(ids.map((i, j) => `${j + 1}. ${labels[i]}`).join("\n"));
    if (mode.value === "plan") {
      input.value = text;
      line("Chưa chạy. Chuyển sang Agent rồi gửi lại để xác nhận.");
      return;
    }
    queue = ids;
    start.textContent = "Xác nhận chạy · " + ids.length + " bước";
    start.disabled = false;
    bottom();
    if (window.requestAnimationFrame) window.requestAnimationFrame(bottom);
  }
  halt.onclick = () => {
    stop = true;
    halt.disabled = true;
    $("hint").textContent = "Dừng sau bước này";
  };
  async function history() {
    try {
      $("runs").textContent =
        (await invoke("history")).rows.join("\n\n") || "Chưa có lịch sử";
    } catch (e) {
      $("runs").textContent = String(e);
    }
  }
  history();
  async function execute(i) {
    if (i === 0) return (await invoke("diagnose")).api;
    if (i === 2) {
      const r = await invoke("updates");
      return (r.update ? "Có bản mới: " : "Mới nhất trên GitHub: ") + r.latest;
    }
    if (i === 3) {
      if (!$("raw").value.trim()) {
        drawer("tools");
        $("logs").open = true;
        $("logs").scrollIntoView();
        throw Error("Chọn log trong mục Starling rồi quay lại chạy tiếp");
      }
      run();
      $("logs").open = true;
      return $("out").value;
    }
    return (
      await invoke("center", {
        op: i === 5 ? "tools" : i === 1 ? "info" : "backup",
      })
    ).text;
  }
  start.onclick = async () => {
    if (busy || start.disabled) return;
    const lock = [input, mode, $("fresh"), $("toggle"), $("menu"), $("more")];
    busy = true;
    stop = false;
    lock.forEach((b) => (b.disabled = true));
    start.disabled = true;
    $("plan").hidden = true;
    halt.hidden = !!chat;
    halt.disabled = false;
    const group = line("", "", "details");
    group.open = true;
    const title = line("Đang chạy", "working", "summary", group);
    let done = 0;
    try {
      if (chat) {
        if (!window.luros.sendPrompt)
          throw Error("Luros không hỗ trợ gửi chat");
        await window.luros.sendPrompt(chat);
        title.textContent =
          "Đã chuyển sang Luros · Xem trả lời trong chat Luros";
        chat = "";
        return;
      }
      for (const i of queue) {
        if (stop) break;
        title.textContent = `Đang chạy ${done + 1}/${queue.length}`;
        const box = line("", "", "details", group),
          row = line(names[i], "working", "summary", box);
        const t = Date.now();
        const ticker = setInterval(
          () =>
            (row.textContent =
              names[i] + " · " + ((Date.now() - t) / 1000).toFixed(1) + " s"),
          250,
        );
        try {
          const result = await execute(i);
          if (!result) throw Error("Không có kết quả");
          row.textContent = `✓ ${names[i]} · ${((Date.now() - t) / 1000).toFixed(1)} s`;
          line(result, "", "pre", box);
          copyResult(box, result);
          box.open = queue.length === 1;
          done++;
        } catch (e) {
          box.open = true;
          row.textContent = "✗ " + names[i];
          line(String(e), "", "pre", box);
          copyResult(box, String(e));
          break;
        } finally {
          clearInterval(ticker);
          row.className = "";
        }
      }
      const status =
        done === queue.length ? "Hoàn tất" : stop ? "Đã dừng" : "Lỗi";
      title.textContent = `${status} · ${done}/${queue.length}`;
      const entry =
        new Date().toLocaleString() +
        " · " +
        status +
        " · " +
        queue.map((i) => names[i]).join(" → ");
      queue = queue.slice(done);
      try {
        await invoke("record", { entry });
        await history();
      } catch (e) {
        line("Không lưu được lịch sử: " + e);
      }
    } catch (e) {
      title.textContent = "Chưa xác nhận gửi: " + String(e);
      chat = "";
    } finally {
      title.className = "";
      $("hint").textContent =
        mode.value === "chat" ? "Có thể tốn token" : "Local";
      busy = false;
      lock.forEach((b) => (b.disabled = false));
      halt.hidden = true;
      $("plan").hidden = false;
      start.disabled = !queue.length;
      start.textContent = queue.length
        ? "Tiếp từ " + names[queue[0]]
        : "Xác nhận chạy";
      bottom();
    }
  };
})();
