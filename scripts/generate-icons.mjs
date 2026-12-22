// Zero-dependency PNG icon generator for Studio Clock PWA.
// Produces public/pwa-192x192.png and public/pwa-512x512.png matching the OLED matte dark theme.
import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const publicDir = path.resolve(__dirname, '..', 'public');

const CRC_TABLE = new Uint32Array(256);
for (let i = 0; i < 256; i++) {
  let c = i;
  for (let k = 0; k < 8; k++) {
    c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  }
  CRC_TABLE[i] = c >>> 0;
}

function crc32(buf) {
  let crc = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    crc = CRC_TABLE[(crc ^ buf[i]) & 0xff] ^ (crc >>> 8);
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function makeChunk(type, data) {
  const typeBuf = Buffer.from(type, 'ascii');
  const lenBuf = Buffer.alloc(4);
  lenBuf.writeUInt32BE(data.length, 0);
  const crcInput = Buffer.concat([typeBuf, data]);
  const crcBuf = Buffer.alloc(4);
  crcBuf.writeUInt32BE(crc32(crcInput), 0);
  return Buffer.concat([lenBuf, typeBuf, data, crcBuf]);
}

function encodePng(width, height, rgba) {
  const signature = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(width, 0);
  ihdr.writeUInt32BE(height, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // color type RGBA
  ihdr[10] = 0; // compression
  ihdr[11] = 0; // filter
  ihdr[12] = 0; // interlace

  const stride = width * 4;
  const raw = Buffer.alloc((stride + 1) * height);
  for (let y = 0; y < height; y++) {
    const rowStart = y * (stride + 1);
    raw[rowStart] = 0; // filter type None
    rgba.copy(raw, rowStart + 1, y * stride, y * stride + stride);
  }

  const compressed = zlib.deflateSync(raw, { level: 9 });
  return Buffer.concat([
    signature,
    makeChunk('IHDR', ihdr),
    makeChunk('IDAT', compressed),
    makeChunk('IEND', Buffer.alloc(0)),
  ]);
}

function clamp01(v) {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}

function roundedRectSdf(px, py, cx, cy, halfW, halfH, r) {
  const qx = Math.abs(px - cx) - (halfW - r);
  const qy = Math.abs(py - cy) - (halfH - r);
  const outside = Math.hypot(Math.max(qx, 0), Math.max(qy, 0));
  const inside = Math.min(Math.max(qx, qy), 0);
  return outside + inside - r;
}

function segmentDist(px, py, ax, ay, bx, by) {
  const pax = px - ax;
  const pay = py - ay;
  const bax = bx - ax;
  const bay = by - ay;
  const h = clamp01((pax * bax + pay * bay) / (bax * bax + bay * bay));
  return Math.hypot(pax - bax * h, pay - bay * h);
}

function blend(dst, r, g, b, a) {
  const alpha = clamp01(a);
  if (alpha <= 0) return;
  const inv = 1 - alpha;
  dst[0] = dst[0] * inv + r * alpha;
  dst[1] = dst[1] * inv + g * alpha;
  dst[2] = dst[2] * inv + b * alpha;
}

function renderIcon(size) {
  const rgba = Buffer.alloc(size * size * 4);
  const samples = 3;
  const invSamples = 1 / samples;
  const aa = 1.2 / size;

  const startAngle = -Math.PI / 2;
  const sweep = (250 * Math.PI) / 180;
  const endAngle = startAngle + sweep;
  const ringR = 0.258;
  const ringHalf = 0.0255;
  const startX = 0.5 + Math.cos(startAngle) * ringR;
  const startY = 0.5 + Math.sin(startAngle) * ringR;
  const endX = 0.5 + Math.cos(endAngle) * ringR;
  const endY = 0.5 + Math.sin(endAngle) * ringR;

  const out = [0, 0, 0];

  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      let accR = 0;
      let accG = 0;
      let accB = 0;

      for (let sy = 0; sy < samples; sy++) {
        const ny = (y + (sy + 0.5) * invSamples) / size;
        for (let sx = 0; sx < samples; sx++) {
          const nx = (x + (sx + 0.5) * invSamples) / size;

          // Deep OLED background #060608
          out[0] = 6;
          out[1] = 6;
          out[2] = 8;

          // Elevated bento surface card
          const cardD = roundedRectSdf(nx, ny, 0.5, 0.5, 0.422, 0.422, 0.105);
          if (cardD < aa) {
            const cardA = clamp01(0.5 - cardD / aa);
            const t = clamp01((ny - 0.078) / 0.844);
            const cr = 30 * (1 - t) + 20 * t;
            const cg = 30 * (1 - t) + 20 * t;
            const cb = 34 * (1 - t) + 23 * t;
            blend(out, cr, cg, cb, cardA);
          }

          // Hairline card border rgba(255,255,255,0.09)
          const borderDist = Math.abs(cardD) - 0.004;
          if (borderDist < aa) {
            const borderA = clamp01(0.5 - borderDist / aa) * (ny < 0.32 ? 0.13 : 0.075);
            blend(out, 255, 255, 255, borderA);
          }

          // Circular track #2C2C30
          const distCenter = Math.hypot(nx - 0.5, ny - 0.5);
          const trackD = Math.abs(distCenter - ringR) - ringHalf;
          if (trackD < aa) {
            const trackA = clamp01(0.5 - trackD / aa);
            blend(out, 44, 44, 48, trackA);
          }

          // Crisp white progress arc with rounded caps
          let angle = Math.atan2(ny - 0.5, nx - 0.5) - startAngle;
          while (angle < 0) angle += Math.PI * 2;
          while (angle >= Math.PI * 2) angle -= Math.PI * 2;

          let arcD;
          if (angle <= sweep) {
            arcD = Math.abs(distCenter - ringR) - ringHalf;
          } else {
            const dStart = Math.hypot(nx - startX, ny - startY) - ringHalf;
            const dEnd = Math.hypot(nx - endX, ny - endY) - ringHalf;
            arcD = Math.min(dStart, dEnd);
          }
          if (arcD < aa) {
            const arcA = clamp01(0.5 - arcD / aa);
            blend(out, 255, 255, 255, arcA);
          }

          // Secondary hand #8E8E93 (pointing toward ~4 o'clock)
          const secHandD = segmentDist(nx, ny, 0.5, 0.5, 0.609, 0.563) - 0.0155;
          if (secHandD < aa) {
            blend(out, 142, 142, 147, clamp01(0.5 - secHandD / aa));
          }

          // Primary hand #FFFFFF (pointing to 12 o'clock)
          const mainHandD = segmentDist(nx, ny, 0.5, 0.5, 0.5, 0.359) - 0.0175;
          if (mainHandD < aa) {
            blend(out, 255, 255, 255, clamp01(0.5 - mainHandD / aa));
          }

          // Center hub dot
          const hubD = distCenter - 0.031;
          if (hubD < aa) {
            blend(out, 255, 255, 255, clamp01(0.5 - hubD / aa));
          }

          accR += out[0];
          accG += out[1];
          accB += out[2];
        }
      }

      const idx = (y * size + x) * 4;
      const denom = samples * samples;
      rgba[idx] = Math.round(accR / denom);
      rgba[idx + 1] = Math.round(accG / denom);
      rgba[idx + 2] = Math.round(accB / denom);
      rgba[idx + 3] = 255;
    }
  }

  return encodePng(size, size, rgba);
}

fs.mkdirSync(publicDir, { recursive: true });

for (const size of [192, 512]) {
  const filename = `pwa-${size}x${size}.png`;
  const target = path.join(publicDir, filename);
  const png = renderIcon(size);
  fs.writeFileSync(target, png);
  console.log(`Generated ${filename} (${png.length} bytes)`);
}
