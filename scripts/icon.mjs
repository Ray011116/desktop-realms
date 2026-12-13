// Pixel icon for the Windows executable and tray, stored as an RGBA DIB.
import { mkdirSync, writeFileSync } from "node:fs";
const size = 32,
  stride = size * 4,
  imageSize = (stride + 4) * size;
const b = Buffer.alloc(22 + 40 + imageSize);
b.writeUInt16LE(1, 2);
b.writeUInt16LE(1, 4);
b[6] = size;
b[7] = size;
b.writeUInt16LE(1, 10);
b.writeUInt16LE(32, 12);
b.writeUInt32LE(imageSize + 40, 14);
b.writeUInt32LE(22, 18);
b.writeUInt32LE(40, 22);
b.writeUInt32LE(size, 26);
b.writeUInt32LE(size * 2, 30);
b.writeUInt16LE(1, 34);
b.writeUInt16LE(32, 36);
b.writeUInt32LE(imageSize, 42);
for (let y = 0; y < size; y++)
  for (let x = 0; x < size; x++) {
    let c = 0x163f43;
    if ((x - 21) ** 2 + (y - 10) ** 2 <= 31) c = 0xff9954;
    if (y >= 7 + 1.35 * Math.abs(x - 12)) c = x <= 12 ? 0xffedc1 : 0x87c6ac;
    if (y >= 15 + Math.abs(x - 23)) c = 0x51a99a;
    if (y >= 16 + Math.abs(x - 10) * 0.8) c = 0x277074;
    if (y >= 21 + 2 * Math.sin(x / 4)) c = 0x13363b;
    if ((y === 24 && x >= 5 && x <= 19) || (y === 26 && x >= 14 && x < 26))
      c = 0xffd28c;
    const off = 62 + (31 - y) * stride + x * 4;
    if (Math.max(0, 7 - x, x - 24) ** 2 + Math.max(0, 7 - y, y - 24) ** 2 <= 49)
      b.writeUInt32LE(0xff000000 + c, off);
    else b[62 + size * stride + (31 - y) * 4 + (x >> 3)] |= 128 >> (x % 8);
  }
mkdirSync("src-tauri/icons", { recursive: true });
writeFileSync("src-tauri/icons/icon.ico", b);
