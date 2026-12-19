(() => {
  const get = (id) => document.getElementById(id),
    out = get("progress"),
    yes = get("approve"),
    pin = get("pin");
  let pending = null;
  const reset = () => {
    pending = null;
    yes.hidden = true;
  };
  pin.oninput = () => {
    reset();
    out.textContent = "";
  };
  const buttons = [
    "inventory",
    "snapshot",
    "upgrade",
    "rollback",
    "approve",
  ].map(get);
  async function act(op) {
    const previous = pending,
      code = pin.value.trim().toLowerCase();
    reset();
    buttons.concat(pin).forEach((b) => (b.disabled = true));
    out.textContent = "Đang xử lý…";
    let changed = false;
    try {
      if (op === "update") {
        const r = await window.luros.invoke("updates", {});
        if (!r.update) {
          out.textContent = "Không thấy bản mới hơn v0.5.4";
          return;
        }
        if (!/^[a-f0-9]{64}$/.test(code))
          throw Error(
            "Có v" + r.latest + ". Dán SHA256 được cung cấp riêng rồi tìm lại.",
          );
        pending = { op, v: r.latest, code };
        out.textContent =
          "Tải, kiểm tra SHA256, sao lưu và cài v" + r.latest + "?";
        yes.hidden = false;
      } else if (op === "restore") {
        if (!/^snap-[a-z0-9_]{8}$/.test(code))
          throw Error("Nhập mã snap-… từ danh sách bản sao");
        pending = { op, code };
        out.textContent =
          "Sao lưu bản hiện tại rồi khôi phục " + code + " và ghi chú?";
        yes.hidden = false;
      } else {
        const req = op === "apply" ? previous : { op };
        if (!req) throw Error("Chưa chọn tác vụ");
        const r = await window.luros.invoke("center", req);
        out.textContent = r.text;
        changed = op === "apply";
      }
    } catch (e) {
      out.textContent = String(e);
    } finally {
      buttons.concat(pin).forEach((b) => (b.disabled = changed));
    }
  }
  buttons.forEach(
    (b, i) =>
      (b.onclick = () =>
        act(["info", "backup", "update", "restore", "apply"][i])),
  );
})();
