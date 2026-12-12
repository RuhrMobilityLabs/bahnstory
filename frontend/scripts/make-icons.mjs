// Rasterises the bahnstory logo (public/favicon.svg) into the PNG icons referenced by
// index.html and the web manifest. No dependencies: shapes are drawn analytically with
// 4×4 supersampling and written as PNG with node:zlib. Run: node scripts/make-icons.mjs
import { writeFileSync } from "node:fs";
import { deflateSync } from "node:zlib";

const DARK = [0x15, 0x15, 0x15];
const ORANGE = [0xff, 0x5a, 0x1f];

const inRoundRect = (x, y, rx, ry, w, h, r) => {
  if (x < rx || y < ry || x > rx + w || y > ry + h) return false;
  const cx = Math.min(Math.max(x, rx + r), rx + w - r);
  const cy = Math.min(Math.max(y, ry + r), ry + h - r);
  return (x - cx) ** 2 + (y - cy) ** 2 <= r * r;
};
const inCircle = (x, y, cx, cy, r) => (x - cx) ** 2 + (y - cy) ** 2 <= r * r;
const inTriangle = (x, y, [ax, ay], [bx, by], [cx, cy]) => {
  const d = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
  const u = ((bx - x) * (cy - y) - (by - y) * (cx - x)) / d;
  const v = ((cx - x) * (ay - y) - (cy - y) * (ax - x)) / d;
  return u >= 0 && v >= 0 && u + v <= 1;
};

/** Colour of the logo at logo coordinates (0..64), or null if transparent. */
function logo(x, y, { roundedBackground }) {
  const inBg = roundedBackground ? inRoundRect(x, y, 0, 0, 64, 64, 14) : x >= 0 && y >= 0 && x <= 64 && y <= 64;
  return inBg ? DARK : null;
}
function mark(x, y) {
  const bubble = inRoundRect(x, y, 13, 11, 38, 33, 9) || inTriangle(x, y, [31, 43.9], [19, 53], [21.5, 43.9]);
  if (!bubble) return null;
  const hole =
    inRoundRect(x, y, 19, 17, 11, 10, 2.5) || inRoundRect(x, y, 34, 17, 11, 10, 2.5) || inCircle(x, y, 22.5, 36, 2.5) || inCircle(x, y, 41.5, 36, 2.5);
  return hole ? DARK : ORANGE;
}

function render(size, { roundedBackground = true, markScale = 1 } = {}) {
  const px = new Uint8Array(size * size * 4);
  const S = 4;
  for (let py = 0; py < size; py++) {
    for (let pxx = 0; pxx < size; pxx++) {
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < S; sy++) {
        for (let sx = 0; sx < S; sx++) {
          const x = ((pxx + (sx + 0.5) / S) / size) * 64;
          const y = ((py + (sy + 0.5) / S) / size) * 64;
          // mark coordinates scaled around the centre
          const mx = 32 + (x - 32) / markScale;
          const my = 32 + (y - 32) / markScale;
          const c = mark(mx, my) ?? logo(x, y, { roundedBackground });
          if (c) {
            r += c[0];
            g += c[1];
            b += c[2];
            a += 1;
          }
        }
      }
      const i = (py * size + pxx) * 4;
      px[i] = a ? r / a : 0;
      px[i + 1] = a ? g / a : 0;
      px[i + 2] = a ? b / a : 0;
      px[i + 3] = Math.round((a / (S * S)) * 255);
    }
  }
  return png(size, px);
}

function crc32(buf) {
  let c, crc = 0xffffffff;
  for (const byte of buf) {
    c = (crc ^ byte) & 0xff;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    crc = (crc >>> 8) ^ c;
  }
  return (crc ^ 0xffffffff) >>> 0;
}
function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length);
  const td = Buffer.concat([Buffer.from(type), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(td));
  return Buffer.concat([len, td, crc]);
}
function png(size, rgba) {
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  const raw = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0; y < size; y++) {
    raw[y * (size * 4 + 1)] = 0;
    Buffer.from(rgba.buffer, y * size * 4, size * 4).copy(raw, y * (size * 4 + 1) + 1);
  }
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", deflateSync(raw, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

const out = new URL("../public/", import.meta.url);
writeFileSync(new URL("icon-192.png", out), render(192));
writeFileSync(new URL("icon-512.png", out), render(512));
// iOS rounds corners itself; maskable icons need a full-bleed background with the mark at 80 %.
writeFileSync(new URL("apple-touch-icon.png", out), render(180, { roundedBackground: false }));
writeFileSync(new URL("icon-maskable-512.png", out), render(512, { roundedBackground: false, markScale: 0.8 }));
console.log("icons written");
