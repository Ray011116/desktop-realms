import type { Land } from "./model";
// Reusable pixel drawing primitives. No external assets.
export function paper(w: number, h: number) {
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  return brush(canvas);
}
export function brush(canvas: HTMLCanvasElement) {
  const ctx = canvas.getContext("2d")!;
  function box(
    x: number,
    y: number,
    w: number,
    h: number,
    c: string | CanvasGradient,
  ) {
    ctx.fillStyle = c;
    ctx.fillRect(Math.round(x), Math.round(y), Math.round(w), Math.round(h));
  }
  function line(x: number, y: number, X: number, Y: number, c: string, w = 1) {
    let n = Math.ceil(Math.max(Math.abs(X - x), Math.abs(Y - y), 1));
    for (let i = 0; i <= n; i++)
      box(x + ((X - x) * i) / n, y + ((Y - y) * i) / n, w, w, c);
  }
  function oval(x: number, y: number, w: number, h: number, c: string) {
    for (let i = -h; i <= h; i++) {
      let a = Math.round(w * Math.sqrt(1 - (i * i) / (h * h)));
      box(x - a, y + i, 2 * a + 1, 1, c);
    }
  }
  return { canvas, ctx, box, line, oval };
}
export function path(x: number) {
  return Math.round(
    109 -
      15 * Math.exp(-(((x - 302) / 63) ** 2)) -
      24 * Math.exp(-(((x - 504) / 61) ** 2)) +
      3 * Math.cos(x * 0.043),
  );
}
export function landscape(
  width: number,
  nite: boolean,
  overlay: boolean,
  land?: Land,
) {
  const { canvas, ctx, box, oval, line } = paper(width, 132);
  const left = 320 - Math.round(width / 2),
    right = left + width;
  ctx.translate(-left, 0);
  let seed = land?.seed ?? 7102;
  const lots = land?.sites;
  const kind = land?.kind ?? "宗门";
  const snow = kind === "分峰",
    court = kind === "王朝",
    garden = kind === "世家",
    wild = kind === "妖族",
    cloud = kind === "邻宗";
  const [house, field, water, books, lab, altar] = lots?.map((s) => s.x) ?? [
    102, 146, 226, 294, 398, 506,
  ];
  const tier = (i: number) => lots?.[i]?.tier ?? 1;
  const rnd = () =>
    (seed = (Math.imul(1664525, seed) + 1013904223) >>> 0) / 4294967296;
  const N = (n: number) => Math.floor(rnd() * n),
    pick = (a: string[]) => a[N(a.length)],
    C = (a: string, b: string) => (nite ? b : a);
  // Sky, distant ridge, near ridge, tiles and eaves, each with a dusk palette.
  const [skyTop, far, near, tile, edge] = snow
    ? [
        C("#8ab9de", "#101f42"),
        C("#86aec8", "#5473a1"),
        C("#405e8b", "#233c65"),
        C("#425983", "#2d4162"),
        C("#f5ffff", "#b7e3ff"),
      ]
    : court
      ? [
          C("#ea9763", "#361a32"),
          C("#cF885F", "#92515c"),
          C("#a95039", "#5d3140"),
          C("#ae5120", "#872d27"),
          "#ffc660",
        ]
      : garden
        ? [
            C("#f3bdc5", "#3c294a"),
            C("#c5949c", "#866082"),
            C("#99627d", "#4a3450"),
            C("#534353", "#352d49"),
            "#efae9f",
          ]
        : wild
          ? [
              C("#7ad6c0", "#052836"),
              C("#51ab9b", "#1f7d77"),
              C("#155947", "#12474b"),
              C("#255e4d", "#13454d"),
              "#80f5bc",
            ]
          : cloud
            ? [
                C("#b9a0df", "#231642"),
                C("#a18ec6", "#755896"),
                C("#71539c", "#47346b"),
                C("#5d467d", "#432e68"),
                "#efc3ff",
              ]
            : [
                C("#a9cfd0", "#101d39"),
                C("#91b5ae", "#3b5772"),
                C("#3e7474", "#1c3348"),
                C("#315666", "#20374f"),
                C("#dfa972", "#678790"),
              ];
  const ink = "#142f36",
    lit = "#ffdb84",
    red = court ? "#b92e20" : wild ? "#684331" : "#a64e30";
  function pine(x: number, y: number, h: number, redTree = false) {
    let bark = C("#433e37", "#142532"),
      a = C("#173e39", "#0d2332"),
      b = C("#30604c", "#163949"),
      d = C("#79905e", "#38605c");
    if (snow) {
      b = C("#49748f", "#3e6182");
      d = edge;
    } else if (garden) {
      a = C("#8a4761", "#573451");
      b = C("#e28393", "#b76285");
      d = C("#ffe4dc", "#ffb8cd");
    } else if (wild) {
      a = C("#164334", "#102f32");
      b = C("#247c56", "#18575a");
      d = C("#a2da67", "#53d997");
    } else if (cloud) {
      b = C("#745b8f", "#453561");
      d = C("#ceb3f0", "#aa8ede");
    } else if (redTree || court) {
      a = C("#78372c", "#42283d");
      b = C("#bb4b27", "#833a43");
      d = C("#ff9a46", "#cd6152");
    }
    const bend = N(9) - 4;
    line(x, y, x + bend, y - h, bark, h > 30 ? 3 : 2);
    line(x, y, x - 4, y + 1, bark);
    for (let j = 0; j < 6; j++) {
      let z = j / 6,
        px = x + bend * (0.4 + 0.6 * z),
        py = y - h * (0.4 + z * 0.65);
      let dx = px + (j % 2 ? 1 : -1) * h * 0.34 * (1 - z);
      line(px, py, dx, py - h * 0.1, bark, 2);
      for (let k = 0; k < 6; k++) {
        let X = dx + N(h * 0.36) - h * 0.18,
          Y = py - h * 0.09 - N(4);
        oval(X, Y, Math.ceil(h * 0.14), 2, a);
        oval(X - 1, Y - 2, Math.ceil(h * 0.12), 2, b);
        box(X - 2, Y - 4, N(6) + (snow ? 4 : 1), snow ? 2 : 1, d);
      }
    }
  }
  function roof(x: number, y: number, w: number) {
    const glow = edge;
    for (let i = -w; i <= w; i++) {
      let u = Math.abs(i) / w,
        b = y - Math.round(4 * u ** 7),
        s = y - 3 - Math.round(8 * (1 - u) ** 2 + 3 * u ** 9);
      box(x + i, s, 1, b - s + 2, ink);
      box(
        x + i,
        s,
        1,
        Math.max(1, b - s - 1),
        i % 3
          ? tile
          : court
            ? "#e79a39"
            : garden
              ? "#836977"
              : cloud
                ? "#9072aa"
                : C("#537776", "#395570"),
      );
      box(x + i, b, 1, 1, glow);
      if (snow) box(x + i, s, 1, 2, edge);
    }
    box(x - 5, y - 12, 11, 2, ink);
    box(x, y - 15, 1, 4, glow);
    for (let k of [-1, 1]) box(x + k * w, y - 8, 1, 4, ink);
  }
  function hall(x: number, y: number, w: number, n: number) {
    box(x - w - 3, y - 2, 2 * w + 7, 3, ink);
    box(x - w - 2, y - 2, 2 * w + 5, 1, "#b6b097");
    for (let j = 0; j < n; j++) {
      let h = j ? 9 : 13;
      box(
        x - w,
        y - h - 2,
        2 * w + 1,
        h,
        garden ? C("#fff9e8", "#ab8883") : C("#ecd39c", "#725654"),
      );
      for (let i = -w; i <= w; i += 5) {
        box(x + i, y - h - 2, 2, h + 1, red);
        box(x + i, y - h - 2, 1, h + 1, "#613732");
        if (i + 4 <= w)
          box(x + i + 2, y - h + 1, 3, h - 5, nite ? lit : "#664434");
      }
      box(x - w, y - h - 2, w * 2, 3, "#573833");
      y -= h + 2;
      roof(x, y, w + 6);
      if (!j)
        for (let k of [-1, 1]) {
          box(x + k * (w + 3), y + 1, 1, 4, ink);
          oval(x + k * (w + 3), y + 6, 2, 3, "#dd5228");
          box(x + k * (w + 3), y + 5, 1, 3, lit);
        }
      w -= 5;
      y -= 5;
    }
  }

  if (!overlay) {
    let sky = ctx.createLinearGradient(0, 0, 0, 106);
    sky.addColorStop(0, skyTop);
    sky.addColorStop(0.67, C("#ffe4b7", "#40627b"));
    sky.addColorStop(1, C("#fff5d4", "#8aa49e"));
    box(left, 0, width, 132, sky);
    for (let i = 0; i < width / 4; i++) {
      let x = left + N(width),
        y = N(70);
      if (nite) box(x, y, 1, 1, "#ffffdc90");
    }
  }
  oval(405, 33, 16, 16, C("#ed8a58", "#fff4c6"));
  for (let i = 0; i < 45; i++)
    box(N(640), 12 + N(53), 8 + N(59), 1 + N(2), C("#fff3d364", "#a8ceec22"));
  for (let j = 0; j < 3; j++) {
    let rock = [far, far, near][j];
    let ridges = [
      [18, 92, 145, 239, 350, 455, 565, 626],
      [54, 126, 267, 320, 481, 594],
      [14, 186, 368, 536, 645],
    ][j];
    for (
      let tile = Math.floor(left / 640);
      tile < Math.ceil(right / 640);
      tile++
    )
      for (let peak of ridges) {
        let m = peak + tile * 640;
        let h = 35 + N(46) + j * 5;
        if (peak === 92 || peak === 565) h = 106;
        if (court || garden) h *= 0.64;
        if (cloud) h *= 0.53;
        let w = (snow ? 29 : 17) + N(35),
          r = 0;
        for (let i = -w; i <= w; i++) {
          let u = i / w;
          r = 0.8 * r + N(5) - 2;
          let y = Math.round(
            117 -
              h *
                Math.pow(
                  1 - Math.abs(u) ** (garden ? 2 : 1.32),
                  snow ? 1.15 : 2,
                ) +
              r +
              3 * Math.sin(i * 0.36),
          );
          box(m + i, y, 1, 132 - y, rock);
          box(m + i, y + N(5), 1, 4 + N(45), i < 0 ? "#ffefbb29" : "#102f401e");
          if (N(7) === 0) box(m + i, y - 2, 2, 4, rock);
          if (snow && y < 54 && Math.abs(i) < w * 0.55)
            box(
              m + i,
              y,
              1,
              Math.max(1, Math.min(16, 54 - y) + Math.sin(i * 0.6) * 4),
              C("#ecffff", "#a6d4f0"),
            );
        }
      }
    let fog = ctx.createLinearGradient(0, 38 + j * 18, 0, 106 + j * 8);
    fog.addColorStop(0, "#ffffff00");
    fog.addColorStop(
      1,
      snow
        ? C("#e0f7ff", "#84aaca")
        : wild
          ? C("#c2efaa", "#3a8885")
          : C("#f4edd5", "#789baf"),
    );
    ctx.globalCompositeOperation = "source-atop";
    box(left, 38 + j * 18, width, 100, fog);
    ctx.globalCompositeOperation = "source-over";
  }
  for (let i = 0; i < width / 8; i++)
    oval(
      left + N(width),
      68 + N(51),
      6 + N(55),
      1 + N(4),
      C("#fff7dd62", "#a4d2d632"),
    );
  // Each region has a landmark silhouette that also survives transparent mode.
  if (court) {
    for (let x = left; x < right; x += 8) {
      box(x, 74, 8, 49, C("#964b3e", "#512c39"));
      box(x, 70, 5, 6, C("#964b3e", "#512c39"));
      box(x, 77, 8, 1, edge);
      for (let y = 80; y < 107; y += 4) box(x + (y % 8), y, 7, 1, "#32182545");
    }
    for (let x = 16; x < 640; x += 152) {
      hall(x, 74, 20, 2);
      for (const k of [-1, 1]) {
        box(x + k * 29, 39, 1, 36, ink);
        box(x + k * 29, 40, 9, 21, "#c53629");
        box(x + k * 29 + 3, 44, 3, 8, lit);
        box(x + k * 29, 60, 9, 1, edge);
      }
    }
  }
  if (cloud) {
    for (const [x, y, w] of [
      [94, 36, 31],
      [261, 47, 21],
      [471, 29, 27],
      [573, 48, 18],
    ]) {
      for (let i = -w; i <= w; i++)
        box(
          x + i,
          y,
          1,
          3 + N(9) + (w - Math.abs(i)) * 0.42,
          i < 0 ? far : near,
        );
      oval(x, y, w, 3, near);
      oval(x, y - 2, w, 2, "#ffdfbd");
      pine(x + 6, y - 3, 14);
      if (w >= 27) {
        box(x - 10, y - 12, 15, 9, red);
        roof(x - 3, y - 12, 13);
      }
      for (let j = 0; j < 4; j++)
        box(x + w - 9 + j, y, 1, 18 + N(15), "#eaf6ffac");
    }
  }
  if (garden) {
    for (let x = left; x < right; x += 64) {
      box(x, 81, 64, 42, C("#f3e3cd", "#9d7b81"));
      box(x, 79, 64, 3, tile);
      box(x, 80, 2, 38, red);
      oval(x + 32, 96, 12, 12, tile);
      oval(x + 32, 96, 10, 10, far);
      for (let j = -6; j <= 6; j += 6) box(x + 32 + j, 87, 1, 18, tile);
    }
    for (let x = 14; x < 640; x += 126) {
      pine(x, path(x) - 4, 60);
      for (let j = 0; j < 5; j++) {
        let lx = x + 12 + j * 21,
          ly = 49 + Math.round(8 * Math.sin((j * Math.PI) / 4));
        line(
          lx,
          ly,
          lx + 21,
          49 + Math.round(8 * Math.sin(((j + 1) * Math.PI) / 4)),
          ink,
        );
        oval(lx, ly + 5, 3, 4, "#d74334");
        box(lx - 1, ly + 3, 2, 5, lit);
        box(lx, ly + 10, 1, 4, red);
      }
    }
  }
  function spiritTree(x: number, y: number, scale: number) {
    const crown = y - scale;
    for (const s of [-1, 1]) {
      line(x - 3, y - 8, x + s * 17, y - 2, "#483533", 5);
      line(x - 3, y - 9, x + s * 13, y - 4, "#977043", 2);
      line(x - 3, y - 10, x + s * 5, crown, "#463538", 9);
      line(x, y - 8, x + s * 5, crown, "#997143", 2);
    }
    for (let i = -3; i <= 3; i++) {
      const dx = x + i * 10,
        dy = crown + Math.abs(i) * 5;
      line(x, y - 20, dx, dy, "#563734", 4);
      for (let j = 0; j < 3; j++) {
        const X = dx + N(13) - 6;
        box(X, dy, 1, 9 + N(22), edge);
        oval(X, dy + N(15), 1, 2, lit);
      }
      oval(dx, dy, 17, 10, "#113d42");
      oval(dx, dy - 5, 16, 9, C("#207550", "#1b665c"));
      oval(dx - 2, dy - 9, 12, 6, C("#7bb853", "#299888"));
      for (let j = 0; j < 6; j++) box(dx + N(25) - 12, dy - N(12), 2, 1, edge);
    }
  }
  if (wild)
    for (const x of [5, 165, 310, 461, 623])
      spiritTree(x, path(x) + 4, 54 + N(17));
  for (let i = 0; i < width / 7; i++) {
    let x = left + N(width);
    pine(x, path(x) + 6, 5 + N(12));
  }
  for (let x = left; x < right; x++) {
    let y = path(x),
      height = 4 + N(4);
    box(x, y - 2, 1, 132 - y + 2, pick([ink, ink, "#213e40", "#31504a"]));
    box(x, y + 4, 1, height + N(9), C("#476047", "#243747"));
    box(x, y - 3, 1, height + 3, C("#7a853d", "#31504a"));
    box(x, y - 2, 1, N(2) + 1, C("#babe61", "#456c57"));
    box(x, y, 1, 2, C("#e0bd85", "#87a2a2"));
    box(x, y + 5, 1, N(4), C("#acac50", "#335853"));
    if (snow) box(x, y - 3, 1, 5, edge);
  }
  for (let x = left; x < right; x += 17 + N(28))
    if (x < 0 || x > 640) pine(x, path(x) - 3, 17 + N(45), N(6) === 0);
  for (let [x, h] of [
    [8, 69],
    [45, 39],
    [79, 25],
    [182, 31],
    [199, 23],
    [246, 46],
    [333, 26],
    [349, 37],
    [430, 19],
    [464, 27],
    [549, 39],
    [603, 46],
    [631, 68],
  ])
    if (!lots?.some((s) => Math.abs(x - s.x) < 24))
      pine(x, path(x) - 3, h, (x + seed) % 5 < 2);
  if (kind === "荒野" || kind === "遗址") {
    for (const x of [house, books, lab, altar, field]) {
      const y = path(x) - 3;
      pine(x - 24, y, 26 + N(26));
      if (kind === "遗址") {
        for (let i = 0; i < 4; i++) {
          const h = 5 + N(18);
          box(x - 15 + i * 10, y - h, 4, h, "#635954");
          box(x - 15 + i * 10, y - h, 5, 3, "#90a16c");
        }
        box(x - 20, y - 3, 42, 4, ink);
        line(x - 16, y - 15, x + 6, y - 5, "#794637", 3);
      } else {
        for (let j = 0; j < 6; j++)
          oval(x + N(20) - 10, y - N(9), 5, 3, "#557952");
        if (x === altar)
          for (let j = -2; j <= 2; j++) {
            const h = 18 - Math.abs(j) * 5;
            box(x + j * 4, y - h, 4, h, "#338f86");
            box(x + j * 4, y - h, 2, h - 2, "#91fae4");
          }
      }
    }
    return canvas;
  }
  for (const [x, i] of [
    [house, 0],
    [books, 3],
    [lab, 4],
  ]) {
    const y = path(x) - 3,
      level = tier(i);
    if (i === 3 && wild) {
      spiritTree(x, y, 32 + level * 11);
      for (let j = 0; j < level; j++) {
        const dx = x + (j % 2 ? -9 : 9);
        box(dx - 5, y - 16 - j * 12, 11, 8, red);
        box(dx - 2, y - 14 - j * 12, 5, 5, lit);
        roof(dx, y - 16 - j * 12, 10);
      }
      continue;
    }
    const w = (i === 3 ? 19 : 13) + level * 2;
    if (level === 3) {
      // Flanking galleries, gilded stone steps and roof finials.
      for (const k of [-1, 1]) {
        const dx = x + k * (w + 4);
        box(dx - 5, y - 11, 11, 11, red);
        box(dx - 2, y - 9, 5, 8, lit);
        roof(dx, y - 11, 9);
        box(x + k * (w + 6), y - 27, 2, 8, lit);
      }
      box(x - 16, y, 33, 3, ink);
      box(x - 16, y + 1, 33, 1, lit);
    }
    hall(x, y, w, level);
    if (level >= 2) {
      box(x - 7, y - 14, 15, 5, ink);
      for (let k = -1; k <= 1; k++) box(x + 4 * k - 1, y - 13, 2, 3, lit);
    }
  }
  for (let i = 0; i < 3; i++)
    box(
      altar - 31 + i * 3,
      path(altar) - i * 3,
      62 - i * 6,
      3,
      i == 2 ? "#aab7a5" : "#576666",
    );
  for (let x of [altar - 17, altar + 17]) {
    box(x, path(altar) - 33, 3, 27, red);
    box(x, path(altar) - 10, 4, 5, ink);
  }
  roof(altar + 1, path(altar) - 33, 26);
  if (tier(5) > 1) roof(altar + 1, path(altar) - 46, 18);
  if (tier(5) === 3) {
    roof(altar + 1, path(altar) - 57, 12);
    for (const k of [-1, 1]) {
      box(altar + k * 24, path(altar) - 28, 2, 22, ink);
      oval(altar + k * 24, path(altar) - 30, 3, 4, lit);
    }
  }
  oval(water, path(water) - 5, 10 + 3 * tier(2), 4, "#346972");
  oval(water, path(water) - 6, 9 + 3 * tier(2), 3, "#89dcd6");
  if (tier(2) > 1) {
    box(water - 14, path(water) - 7, 30, 4, ink);
    box(water - 14, path(water) - 7, 30, 1, lit);
    for (const k of [-1, 1]) box(water + k * 12, path(water) - 20, 2, 14, red);
    box(water - 12, path(water) - 20, 26, 2, ink);
    if (tier(2) === 3) roof(water, path(water) - 21, 20);
  }
  for (const s of lots ?? [])
    if (s.tier === 3) {
      box(s.x + 20, path(s.x) - 31, 1, 30, ink);
      box(s.x + 21, path(s.x) - 30, 6, 12, "#bb4927");
      box(s.x + 23, path(s.x) - 27, 2, 5, lit);
    }
  for (const s of lots?.slice(6) ?? []) {
    const x = s.x,
      y = path(x) - 4;
    if (s.kind === "pond") {
      oval(x, y - 2, 18, 4, "#49655c");
      oval(x, y - 3, 15, 3, "#69babc");
      box(x - 7, y - 4, 11, 1, "#fff1ce");
    } else if (s.kind === "inn") {
      hall(x, y, 10, 1);
    } else if (s.kind === "grove") {
      pine(x, y, 28, true);
      for (let k = -13; k <= 13; k += 5) box(x + k, y - 6, 1, 7, ink);
      box(x - 14, y - 4, 28, 1, lit);
    } else {
      box(x - 6, y - 23, 13, 24, ink);
      box(x - 5, y - 22, 11, 22, "#788f87");
      box(x - 8, y - 2, 17, 3, ink);
      for (let k = 0; k < 4; k++) box(x - 1, y - 19 + k * 4, 3, 2, lit);
    }
  }

  if (tier(1) > 1) {
    for (let i = 0; i < tier(1) - 1; i++) {
      const y = path(field) - 10 - i * 10;
      box(field - 19, y, 39, 9, "#78513c");
      box(field - 19, y, 39, 3, "#91a84e");
      for (let j = -16; j <= 16; j += 5) {
        box(field + j, y - 6, 2, 7, "#39653a");
        oval(field + j, y - 6, 2, 2, i ? lit : "#ea6337");
      }
    }
  }
  for (let x = field - 19 - tier(1) * 3; x < field + 19 + tier(1) * 3; x += 5) {
    let y = path(x) - 3,
      h = 5 + N(6);
    box(x, y - h, 1, h + 1, "#45653a");
    box(x - 2, y - 3, 5, 2, "#86a349");
    box(x + 1, y - 5, 3, 1, "#b5be59");
    {
      oval(x, y - h, 2, 1, "#d84e25");
      box(x - 1, y - h - 1, 2, 1, lit);
    }
  }
  for (let x = left; x < right; x += 2)
    if (N(4) === 1)
      box(x, path(x) + 3 + N(4), 2, 2, pick(["#f69948", "#c47541", "#fff0a9"]));

  return canvas;
}
