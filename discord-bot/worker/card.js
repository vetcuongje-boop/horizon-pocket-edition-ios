import { zlibSync } from 'fflate';
// Indexed PNG: one byte per pixel and four colours, no native canvas on Workers.
function chunk(name, data) {
  const bytes = new Uint8Array(12 + data.length),
    view = new DataView(bytes.buffer);
  view.setUint32(0, data.length);
  bytes.set(new TextEncoder().encode(name), 4);
  bytes.set(data, 8);
  let crc = -1;
  for (const b of bytes.subarray(4, -4)) {
    crc ^= b;
    for (let k = 0; k < 8; k++) crc = (crc >>> 1) ^ (crc & 1 ? 0xedb88320 : 0);
  }
  view.setUint32(bytes.length - 4, ~crc);
  return bytes;
}
export function card(title, body, footer) {
  const width = 720,
    height = 258,
    raw = new Uint8Array((width + 1) * height);
  const rect = (x, y, w, h, color) => {
    for (let j = y; j < y + h; j++) {
      const start = j * (width + 1) + 1 + x;
      raw.fill(color, start, start + w);
    }
  };
  rect(0, 0, width, 6, 2);
  rect(28, 32, 9, 13, 1);
  rect(56, 32, 9, 13, 1);
  rect(21, 50, 51, 4, 2);
  function line(str, x, y, color, scale = 1) {
    for (const ch of str.normalize('NFC').toUpperCase()) {
      const [w, ...rows] = FONT[ch] ?? FONT['?'];
      if (x + w * scale > width - 18) break;
      rows.forEach((bits, j) => {
        for (let k = 0; bits; k++, bits >>>= 1)
          if (bits & 1) rect(x + k * scale, y + j * scale, scale, scale, color);
      });
      x += w * scale;
    }
  }
  line('LUROS   /   ' + title, 92, 29, 2);
  line(body, 24, 95, 1, 2);
  line(footer, 25, 201, 3);
  const head = new Uint8Array(13),
    view = new DataView(head.buffer);
  view.setUint32(0, width);
  view.setUint32(4, height);
  head.set([8, 3], 8);
  return new Blob(
    [
      new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]),
      chunk('IHDR', head),
      chunk(
        'PLTE',
        new Uint8Array([23, 24, 31, 250, 250, 254, 255, 73, 92, 189, 191, 208]),
      ),
      chunk('IDAT', zlibSync(raw, { level: 1 })),
      chunk('IEND', []),
    ],
    { type: 'image/png' },
  );
}
