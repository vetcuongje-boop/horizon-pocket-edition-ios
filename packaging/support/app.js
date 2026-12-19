const $ = (id) => document.getElementById(id);
let me,
  room = "",
  last = 0,
  busy = false,
  uploads = false;
function error(e) {
  $("error").textContent =
    {
      400: "Kiểm tra nội dung và tên tệp.",
      401: "Sai thông tin hoặc phiên đã hết hạn.",
      403: "Không có quyền truy cập.",
      409: "Tên đã được sử dụng.",
      413: "Tệp quá lớn.",
      429: "Thử lại sau ít phút.",
      507: "Đã hết dung lượng lưu tệp.",
    }[e.status] || "Mất kết nối. Kiểm tra tin đã gửi trước khi thử lại.";
}
async function api(path, body) {
  const r = await fetch(
    "/" + path,
    body
      ? {
          method: "POST",
          headers: { "X-Starling": "1", "Content-Type": "application/json" },
          body: JSON.stringify(body),
        }
      : {},
  );
  if (!r.ok) throw r;
  return r.json();
}
function enter(user) {
  me = user.name;
  $("auth").hidden = true;
  $("chat").hidden = $("exit").hidden = false;
  $("inbox").hidden = me !== "support";
  switchRoom(me === "support" ? "" : me);
  poll();
}
function switchRoom(id) {
  room = id;
  last = 0;
  $("feed").replaceChildren();
  $("composer").hidden = !room;
  $("identity").textContent = room
    ? "@" + room + " · Quản trị viên Starling"
    : "Chưa có báo cáo";
  $("text").value = "";
  $("file").value = "";
  $("file").onchange();
}
$("login").onsubmit = async (e) => {
  e.preventDefault();
  try {
    enter(
      await api(e.submitter?.value || "login", {
        name: $("name").value,
        password: $("password").value,
      }),
    );
    $("password").value = "";
    $("error").textContent = "";
  } catch (e) {
    error(e);
  }
};
$("exit").onclick = () =>
  api("logout", {})
    .then(() => location.reload())
    .catch(error);
$("inbox").onchange = () => {
  switchRoom($("inbox").value);
  poll();
};
$("template").onclick = () => {
  $("text").value +=
    "\nMáy / iOS / bản Starling:\nMod & pack đang bật:\nCác bước gây lỗi:\nKết quả mong muốn:\nĐiều xảy ra:\n";
};
$("file").onchange = () => {
  $("filename").textContent =
    $("file").files[0]?.name || "Mọi định dạng · 128 MiB/tệp";
};
function display(m) {
  const item = document.createElement("article");
  item.textContent = m.body;
  if (m.sender === me) item.className = "mine";
  if (m.file) {
    const link = document.createElement("a");
    link.href = `/file?room=${room}&id=${m.file}`;
    link.download = m.label;
    link.textContent = `↓ ${m.label} · ${(m.bytes / 1048576).toFixed(2)} MiB`;
    item.append(link);
    if (/\.(png|jpe?g|webp|gif)$/i.test(m.label) && m.bytes <= 8 * 1048576) {
      const button = document.createElement("button");
      button.textContent = "Xem ảnh";
      button.onclick = () => {
        const img = new Image();
        img.alt = "Không thể hiển thị ảnh";
        img.src = link.href;
        button.replaceWith(img);
      };
      item.append(button);
    }
  }
  const time = document.createElement("small");
  time.textContent =
    m.sender + " · " + new Date(m.created).toLocaleString("vi");
  item.append(time);
  $("feed").append(item);
  last = m.id;
}
async function poll() {
  if (!me || busy || document.hidden) return;
  busy = true;
  try {
    if (me === "support" && !uploads) {
      const list = await api("inbox");
      const box = $("inbox");
      box.replaceChildren(
        ...list.map((v) => new Option(v.room + " · #" + v.last, v.room)),
      );
      if (!room && list.length) switchRoom(list[0].room);
      box.value = room;
    }
    if (room) {
      const target = room,
        rows = await api(`messages?room=${room}&after=${last}`);
      if (target !== room) return;
      const feed = $("feed"),
        bottom = feed.scrollHeight - feed.scrollTop - feed.clientHeight < 70;
      rows.forEach(display);
      while (feed.childElementCount > 200) feed.firstChild.remove();
      if (bottom) feed.scrollTop = feed.scrollHeight;
    }
  } catch (e) {
    if (e.status === 401) location.reload();
    else error(e);
  } finally {
    busy = false;
  }
}
function upload(file) {
  return new Promise((resolve, reject) => {
    const x = new XMLHttpRequest();
    x.open(
      "POST",
      `/upload?room=${room}&name=${encodeURIComponent(file.name)}`,
    );
    x.setRequestHeader("X-Starling", "1");
    x.upload.onprogress = (e) => {
      $("progress").value = e.loaded / file.size;
    };
    x.onload = () => (x.status === 200 ? resolve() : reject(x));
    x.onerror = () => reject(x);
    x.send(file);
  });
}
$("composer").onsubmit = async (e) => {
  e.preventDefault();
  if (uploads || !room) return;
  const file = $("file").files[0],
    body = $("text").value.trim();
  if (file?.size > 128 * 1048576) return error({ status: 413 });
  $("error").textContent = "";
  uploads = true;
  const fields = ["inbox", "file", "text", "template", "send", "exit"];
  fields.forEach((id) => ($(id).disabled = true));
  try {
    if (body) {
      await api(`text?room=${room}`, { body });
      $("text").value = "";
    }
    if (file) {
      $("progress").value = 0;
      $("progress").hidden = false;
      await upload(file);
      $("file").value = "";
      $("file").onchange();
    }
    await poll();
  } catch (e) {
    error(e);
  } finally {
    uploads = false;
    fields.forEach((id) => ($(id).disabled = false));
    $("progress").hidden = true;
  }
};
api("me")
  .then(enter)
  .catch((e) => {
    if (e.status !== 401) error(e);
  });
setInterval(poll, 3500);
document.addEventListener("visibilitychange", poll);
