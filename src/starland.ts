import { paper, path } from "./paint";
import { robes, type Land } from "./model";

// One cached diorama per location, light level and set of construction tiers.
const schemes: Record<string, string[]> = {
  王都: [
    "#99cfe2",
    "#ffdcaa",
    "#6e93ac",
    "#365977",
    "#336097",
    "#dc4734",
    "#7e9c52",
  ],
  森庭: [
    "#9ddcc4",
    "#fff4be",
    "#549e88",
    "#255c58",
    "#226862",
    "#ddad49",
    "#77b25d",
  ],
  矿堡: [
    "#ce8660",
    "#ffda94",
    "#905c55",
    "#503e4d",
    "#71433a",
    "#ffac44",
    "#a88450",
  ],
  花都: [
    "#f0aec2",
    "#ffe0c6",
    "#c28aa3",
    "#784875",
    "#943958",
    "#fadd79",
    "#c06776",
  ],
  夜港: [
    "#414b87",
    "#e89991",
    "#554d82",
    "#2f385e",
    "#36427a",
    "#7aebe5",
    "#527378",
  ],
  龙岭: [
    "#e48263",
    "#ffd58b",
    "#a44a44",
    "#4e3048",
    "#842736",
    "#ffb634",
    "#995240",
  ],
  云海: [
    "#73bfe8",
    "#fffdeb",
    "#739ccd",
    "#485b97",
    "#37799e",
    "#ffeaab",
    "#8bad89",
  ],
  金枝岛: [
    "#ffca7b",
    "#ffe8b9",
    "#c57449",
    "#713f46",
    "#905330",
    "#fed353",
    "#cd8735",
  ],
  星门: [
    "#6b539c",
    "#e9c1ef",
    "#8561a5",
    "#453777",
    "#53428c",
    "#8ef4ff",
    "#526690",
  ],
};
export const starland = (l?: Land) => !!l && Object.hasOwn(schemes, l.kind);
const ink = "#1e2639",
  gold = "#ffdb72";
export function town(width: number, dark: boolean, overlay: boolean, l: Land) {
  const { canvas, ctx, box, line, oval } = paper(width, 132);
  const [sky, sun, hill, far, roof, accent, turf] = schemes[l.kind];
  let seed = l.seed;
  const rnd = (n: number) => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return Math.floor((seed / 4294967296) * n);
  };
  const left = 320 - Math.round(width / 2),
    right = left + width;
  ctx.translate(-left, 0);
  const night = dark || l.kind === "夜港" || l.kind === "星门";
  const shade = (c: string, n: string) => (dark ? n : c);
  const stone = shade("#dec7a0", "#89809a"),
    light = shade("#fff1bf", "#c1b3b6"),
    shale = shade("#8e766c", "#484561");
  const k = l.kind,
    grove = ["森庭", "花都", "金枝岛"].includes(k),
    crags = k === "矿堡" || k === "龙岭";
  if (!overlay) {
    const wash = ctx.createLinearGradient(0, 0, 0, 102);
    wash.addColorStop(0, shade(sky, "#131d3d"));
    wash.addColorStop(1, shade(sun, far));
    box(left, 0, width, 132, wash);
  }
  if (night)
    for (let j = 0; j < width / 7; j++)
      box(left + rnd(width), 4 + rnd(70), 1, 1, "#fff2bdad");
  oval(443, 27, 15, 15, night ? "#ffefb9" : "#fff7ca");
  for (let j = 0; j < width / 42; j++) {
    const x = left + rnd(width),
      y = 20 + rnd(51);
    oval(x, y, 24, 2, "#fff0d66b");
    oval(x - 6, y - 2, 10, 3, "#fff0d658");
  }
  for (let depth = 0; depth < 2; depth++) {
    for (let x = left; x < right; x++) {
      const y =
        68 +
        depth * 13 +
        Math.sin((x + (l.seed % 93)) / 33) * 9 -
        (crags ? 32 : 18) * Math.abs(Math.sin(x / 57)) +
        Math.sin(x / 12) * 4 +
        rnd(3);
      box(x, y, 1, 132 - y, depth ? far : hill);
      if (crags && depth === 0)
        box(x, y, 1, 2 + rnd(4), k === "矿堡" ? "#ffbe82" : "#ff9b68");
    }
    for (let x = left; x < right; x += 14 + rnd(36)) {
      const h = 17 + rnd(31),
        y = 89 + depth * 8;
      const col = depth ? far : hill;
      if (!grove && !crags) {
        box(x, y - h, 11, h, col);
        for (let i = 0; i < 14; i++)
          box(
            x + Math.floor(i * 0.43),
            y - h - i,
            Math.max(1, 11 - i * 0.8),
            1,
            col,
          );
        for (let i = 0; i < 3; i++)
          box(x + 2 + i * 3, y - h + 4, 1, 3, "#ffe4a37a");
      } else if (grove) {
        oval(x, y - h, 24, 10, col);
        box(x - 2, y - h, 5, h, col);
      }
    }
    const mist = ctx.createLinearGradient(0, 41, 0, 102);
    mist.addColorStop(0, "#fff5de00");
    mist.addColorStop(1, shade(sun + "a0", "#717aa28c"));
    ctx.globalCompositeOperation = "source-atop";
    box(left, 41, width, 72, mist);
    ctx.globalCompositeOperation = "source-over";
  }
  if (k === "夜港" || k === "云海" || k === "金枝岛") {
    box(
      left,
      76,
      width,
      56,
      shade(k === "云海" ? "#c1dfec" : "#417a97", "#305476"),
    );
    for (let i = 0; i < width / 3; i++)
      box(left + rnd(width), 77 + rnd(28), rnd(23), 1, "#fff5be70");
  }
  function tree(x: number, y: number, h: number) {
    const leaf =
      k === "花都"
        ? "#ff98b7"
        : k === "金枝岛"
          ? "#ffba32"
          : k === "龙岭"
            ? "#c15136"
            : k === "星门"
              ? "#9174d6"
              : "#59a360";
    box(x - 2, y - h, 5, h, "#493840");
    line(x, y - h * 0.45, x + 12, y - h, "#493840", 2);
    for (let j = 0; j < 12; j++) {
      const u = x + rnd(29) - 14,
        v = y - h + rnd(13) - 6;
      oval(u, v, 9, 7, far);
      oval(u - 1, v - 3, 8, 6, leaf);
      box(u - 6, v - 8, 6, 2, "#fff08185");
      if (grove && j % 3 === 0) box(u, v + 4, 1, 11 + rnd(17), leaf);
    }
  }
  for (let x = left; x < right; x += 33 + rnd(32)) {
    if (l.sites.every((s) => Math.abs(s.x - x) > 27))
      tree(x, path(x), grove ? 46 + rnd(26) : 19 + rnd(24));
  }
  for (let x = left; x < right; x++) {
    const y = path(x);
    box(x, y - 4, 1, 140 - y, ink);
    box(x, y - 2, 1, 6 + rnd(6), shale);
    box(x, y - 5, 1, 6, turf);
    box(x, y - 1, 1, 3, "#dbb67f");
    if (!rnd(4)) box(x, y + 3 + rnd(12), 2, 3, far);
    if (!rnd(7)) box(x, y - 6 - rnd(2), 2, 2, accent);
  }
  const windowAt = (x: number, y: number) => {
    box(x - 2, y - 1, 5, 9, ink);
    box(x - 1, y - 2, 3, 1, ink);
    box(x - 1, y, 3, 6, night ? gold : "#6e8792");
    box(x - 1, y + 2, 3, 1, ink);
  };
  function flag(x: number, y: number) {
    box(x, y - 15, 1, 16, ink);
    box(x, y - 15, 2, 2, gold);
    for (let i = 0; i < 13; i++)
      box(x + 1 + i, y - 13 + Math.sin(i * 0.45), 1, 7 - i * 0.27, accent);
    box(x + 4, y - 11, 3, 3, gold);
  }
  function spire(x: number, y: number, w: number, h: number) {
    for (let i = 0; i < h; i++) {
      const b = Math.floor(w * (1 - i / h));
      box(x - b - 1, y - i, 2 * b + 3, 1, ink);
      box(x - b, y - i, 2 * b + 1, 1, roof);
      box(x - b, y - i, Math.max(1, b * 0.68), 1, "#fff6ee4c");
      if (i % 5 === 0) box(x - b, y - i, 2 * b, 1, "#130f3159");
    }
    box(x - w - 1, y, w * 2 + 3, 2, ink);
    box(x - w, y, w * 2 + 1, 1, accent);
    box(x - 1, y - h, 3, 3, gold);
  }
  function tower(x: number, y: number, h: number, w: number, point = true) {
    box(x - w - 1, y - h, 2 * w + 3, h, ink);
    box(x - w, y - h, 2 * w + 1, h, stone);
    box(x - w, y - h, 4, h, light);
    box(x + Math.round(w * 0.4), y - h, Math.ceil(w * 0.6), h, shale);
    for (let i = 0; i < h; i += 5)
      box(x - w + rnd(w * 2 - 2), y - i, 3, 1, "#4c384950");
    for (let i = 10; i < h; i += 17) windowAt(x, y - i);
    box(x - w - 2, y - h, 2 * w + 5, 3, ink);
    box(x - w - 2, y - h - 2, w * 2 + 5, 3, stone);
    if (point) spire(x, y - h - 2, w + 3, Math.round(w * 1.8));
    else
      for (let i = -w - 2; i < w + 2; i += 6)
        box(x + i, y - h - 6, 4, 5, stone);
  }
  function house(x: number, y: number, tier: number) {
    const h = 14 + tier * 7;
    box(x - 17, y - h, 35, h, ink);
    box(x - 16, y - h, 33, h - 2, light);
    for (let i = -15; i <= 15; i += 10) box(x + i, y - h, 2, h, "#714338");
    for (let j = 12; j < h; j += 12) {
      box(x - 17, y - j, 35, 2, "#653735");
      windowAt(x - 9, y - j + 3);
      windowAt(x + 10, y - j + 3);
      line(x - 4, y - j, x + 4, y - j + 10, shale);
    }
    box(x - 3, y - 10, 7, 10, ink);
    box(x - 2, y - 9, 5, 9, "#985b38");
    box(x + 8, y - h - 12, 5, 12, shale);
    spire(x, y - h, 21, 14);
    box(x - 4, y - h - 7, 9, 7, stone);
    spire(x, y - h - 7, 6, 5);
    box(x - 1, y - h - 5, 3, 4, ink);
  }
  for (const [i, s] of l.sites.entries()) {
    const x = s.x,
      y = path(x) - 3,
      t = s.tier;
    if (i === 0 || i === 4) {
      house(x, y, t);
      if (i === 4) box(x + 17, y - 9, 7, 6, "#c67042");
    }
    if (i === 1) {
      const h = 25 + t * 6;
      house(x, y, t);
      tower(x - 20, y, h, 7);
      tower(x + 20, y, h, 7);
      flag(x - 20, y - h - 14);
      box(x - 6, y - 21, 13, 11, accent);
      box(x - 1, y - 20, 3, 8, gold);
      box(x - 4, y - 18, 9, 3, gold);
    }
    if (i === 2) {
      box(x - 19, y - 12, 39, 12, "#773e31");
      box(x - 18, y - 11, 37, 6, "#422c2f");
      for (let j = -4; j <= 4; j++) {
        box(x + j * 5 - 2, y - 20, 5, 10, j % 2 ? accent : light);
        box(x + j * 4, y - 6, 3, 3, j % 2 ? gold : "#ec7043");
      }
      if (t > 1) flag(x - 17, y - 20);
    }
    if (i === 5) {
      for (const sign of [-1, 1]) tower(x + sign * 16, y, 18 + t * 5, 6, false);
      box(x - 13, y - 19, 27, 6, stone);
      box(x - 13, y - 20, 27, 2, ink);
      flag(x + 16, y - t * 5 - 24);
    }
    if (i !== 3) continue;
    if (grove && k !== "花都") {
      tree(x, y, 60);
      tree(x + 19, y, 43);
      tree(x - 19, y, 45);
      house(x, y - 13, t);
      box(x - 2, y - 14, 5, 14, shale);
    } else if (k === "星门") {
      for (const side of [-1, 1]) tower(x + side * 27, y, 40, 5);
      for (let j = 0; j < 95; j++) {
        const a = j * 0.066;
        box(
          x + Math.cos(a) * 21,
          y - 32 + Math.sin(a) * 30,
          3,
          3,
          j % 3 ? accent : gold,
        );
      }
      for (let j = 0; j < 24; j++)
        box(x + rnd(26) - 13, y - 44 + rnd(30), 1, 2, "#fff6ee");
    } else if (k === "夜港") {
      tower(x, y, 55, 9, false);
      for (let j = 10; j <= 40; j += 15) box(x - 9, y - j, 19, 6, "#b83739");
      box(x - 8, y - 68, 16, 10, gold);
      spire(x, y - 68, 13, 12);
      for (let j = 0; j < 74; j++)
        box(x - j - 7, y - 63 - j * 0.14, 1, 4 + j * 0.29, "#fff4a64a");
    } else if (k === "云海") {
      for (let j = -1; j <= 1; j++)
        line(x + j * 17, y - 44, x + j * 8, y - 14, ink);
      oval(x, y - 49, 32, 17, ink);
      oval(x, y - 50, 30, 15, light);
      oval(x, y - 50, 18, 15, accent);
      oval(x, y - 50, 9, 15, roof);
      box(x - 15, y - 19, 30, 10, shale);
      box(x - 10, y - 16, 19, 3, gold);
    } else if (k === "矿堡") {
      tower(x - 18, y, 47, 10, false);
      tower(x + 18, y, 40, 10, false);
      tower(x, y, 32, 13, false);
      box(x - 8, y - 22, 17, 21, ink);
      oval(x, y - 10, 6, 9, "#f06826");
      oval(x, y - 7, 3, 6, gold);
    } else if (k === "花都") {
      tower(x, y, 32, 13);
      for (const a of [-1, 1]) {
        tower(x + a * 21, y, 23, 6);
        tree(x + a * 37, y, 25);
      }
      for (let i = -30; i <= 30; i += 6)
        oval(x + i, y - 20 + Math.cos(i / 12) * 6, 2, 3, gold);
    } else {
      tower(x - 20, y, 35, 8);
      tower(x + 20, y, 35, 8);
      tower(x, y, 49, 10);
      flag(x, y - 69);
      if (k === "王都") {
        oval(x, y - 40, 7, 7, ink);
        oval(x, y - 40, 6, 6, light);
        line(x, y - 40, x + 3, y - 42, ink);
        line(x, y - 40, x, y - 45, ink);
      } else
        for (let j = 0; j < 9; j++)
          line(
            x - 40 + j * 10,
            y,
            x - 36 + j * 10,
            y - 12 - rnd(13),
            accent,
            3,
          );
    }
  }
  return canvas;
}

export function traveler(
  look: number,
  job: number,
  race: string,
  frame: number,
  advanced: boolean,
) {
  const { canvas, box, oval, line } = paper(23, 26);
  const c = robes[look % robes.length],
    trim = ["#bcd5dc", "#fff3c7", "#ad8ae0", "#86b989", "#fdaf57", "#f796af"][
      job
    ];
  const skin =
    race === "兽人" ? "#a5ce77" : race === "吸血鬼" ? "#e9dafe" : "#ffd59d";
  const y = frame === 1 ? 0 : 1;
  for (const s of [-1, 1]) box(10 + s * (frame + 1), 22, 3, 3, ink);
  box(5, 14 + y, 12, 8, ink);
  box(6, 15 + y, 10, 6, c);
  box(8, 15 + y, 5, 5, trim);
  box(6, 19 + y, 10, 1, "#654235");
  box(11, 19 + y, 2, 1, gold);
  box(5, 6 + y, 12, 10, ink);
  box(7, 8 + y, 10, 7, skin);
  box(9, 10 + y, 1, 2, ink);
  box(14, 10 + y, 1, 2, ink);
  box(11, 13 + y, 2, 1, "#ac604a");
  if (race === "精灵" || race === "半精灵")
    for (const k of [-1, 1])
      line(
        11 + k * 5,
        11 + y,
        11 + k * (race === "精灵" ? 10 : 8),
        8 + y,
        skin,
        2,
      );
  if (race === "矮人") {
    box(6, 13 + y, 10, 4, "#944721");
    box(8, 16 + y, 6, 3, "#de8741");
  }
  if (race === "龙人")
    for (const k of [-1, 1])
      line(10 + k * 5, 7 + y, 11 + k * 8, 2 + y, gold, 2);
  if (race === "吸血鬼") {
    box(5, 6 + y, 12, 2, "#d6c4ee");
    box(6, 15 + y, 10, 2, "#bf2a46");
  }
  if (job === 0) {
    box(5, 4 + y, 13, 4, "#6d859c");
    box(6, 5 + y, 9, 1, "#e7f1fa");
    box(9, 2 + y, 4, 3, c);
  }
  if (job === 1) {
    box(5, 6 + y, 12, 2, trim);
    box(10, 4 + y, 3, 5, gold);
  }
  if (job === 2) {
    for (let i = 0; i < 8; i++) box(3 + i, 8 + y - i, 17 - i * 2, 1, "#4c397d");
    box(4, 7 + y, 15, 1, gold);
  }
  if (job === 3) {
    box(5, 4 + y, 12, 4, "#395451");
    box(6, 13 + y, 11, 3, "#395451");
  }
  if (job === 4) {
    oval(10, 6 + y, 8, 2, c);
    line(6, 6 + y, 3, 1 + y, gold, 2);
  }
  if (job === 5) {
    box(5, 6 + y, 12, 2, "#c14460");
    oval(5, 6 + y, 3, 2, trim);
    box(5, 6 + y, 1, 1, gold);
  }
  if (advanced) {
    box(6, 16 + y, 1, 5, gold);
    box(14, 16 + y, 1, 5, gold);
    box(11, 15 + y, 2, 2, gold);
  }
  return canvas;
}
