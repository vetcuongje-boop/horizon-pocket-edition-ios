import { readFileSync } from 'node:fs';
import { build } from 'esbuild';
import { createCanvas, GlobalFonts } from '@napi-rs/canvas';
import { createRequire } from 'node:module';
GlobalFonts.registerFromPath(
  createRequire(import.meta.url).resolve(
    'dejavu-fonts-ttf/ttf/DejaVuSans-Bold.ttf',
  ),
  'Luros',
);
const c = createCanvas(21, 28).getContext('2d');
c.font = 'bold 18px Luros';
const font = {};
for (const ch of 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,:;!?@#%&*()[]/+-_=|–•ĐÀÁẢÃẠĂẰẮẲẴẶÂẦẤẨẪẬÈÉẺẼẸÊỀẾỂỄỆÌÍỈĨỊÒÓỎÕỌÔỒỐỔỖỘƠỜỚỞỠỢÙÚỦŨỤƯỪỨỬỮỰỲÝỶỸỴ') {
  c.clearRect(0, 0, 21, 28);
  c.fillText(ch, 0, 22);
  const pixels = c.getImageData(0, 0, 21, 28).data;
  const rows = Array(28).fill(0);
  for (let i = 0; i < 588; i++)
    if (pixels[i * 4 + 3] > 90) rows[Math.floor(i / 21)] |= 1 << (i % 21);
  font[ch] = [Math.ceil(c.measureText(ch).width), ...rows];
}
await build({
  entryPoints: ['index.js'],
  outfile: 'luros.mjs',
  bundle: true,
  format: 'esm',
  platform: 'browser',
  define: { FONT: JSON.stringify(font) },
  legalComments: 'inline',
  banner: {
    js: [
      'node_modules/fflate/LICENSE',
      '../node_modules/dejavu-fonts-ttf/LICENSE',
    ]
      .map((p) => '/*\n' + readFileSync(p, 'utf8').trim() + '\n*/')
      .join('\n'),
  },
});
