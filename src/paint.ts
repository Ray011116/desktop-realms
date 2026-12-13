import type { Land } from "./model";
// Reusable pixel drawing primitives. No external assets.
export function paper(w: number, h: number) {
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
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
  const [house, field, water, books, lab, altar] = lots?.map((s) => s.x) ?? [
    102, 146, 226, 294, 398, 506,
  ];
  const tier = (i: number) => lots?.[i]?.tier ?? 1;
  const rnd = () =>
    (seed = (Math.imul(1664525, seed) + 1013904223) >>> 0) / 4294967296;
  const N = (n: number) => Math.floor(rnd() * n),
    pick = (a: string[]) => a[N(a.length)],
    C = (a: string, b: string) => (nite ? b : a);
  const ink = "#142f36",
    lit = "#ffdb84",
    red = "#a64e30";
  function pine(x: number, y: number, h: number, redTree = false) {
    let bark = C("#433e37", "#142532"),
      a = C("#173e39", "#0d2332"),
      b = C("#30604c", "#163949"),
      d = C("#79905e", "#38605c");
    if (redTree) {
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
        box(X - 2, Y - 4, N(6) + 1, 1, d);
      }
    }
  }
  function roof(x: number, y: number, w: number) {
    const glow = C("#dfa972", "#678790");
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
        i % 3 ? C("#315666", "#20374f") : C("#537776", "#395570"),
      );
      box(x + i, b, 1, 1, glow);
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
      box(x - w, y - h - 2, 2 * w + 1, h, C("#ecd39c", "#725654"));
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
    sky.addColorStop(
      0,
      C(
        ["#a9cfd0", "#b2c9c5", "#f8d5b0", "#cbc9dc", "#b4d7c1", "#b3d2e4"][
          seed % 6
        ],
        "#101d39",
      ),
    );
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
    let rock = [
      C("#91b5ae", "#3b5772"),
      C("#659996", "#29415d"),
      C("#3e7474", "#1c3348"),
    ][j];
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
        let w = 17 + N(35),
          r = 0;
        for (let i = -w; i <= w; i++) {
          let u = i / w;
          r = 0.8 * r + N(5) - 2;
          let y = Math.round(
            117 -
              h * Math.pow(1 - Math.abs(u) ** 1.32, 2) +
              r +
              3 * Math.sin(i * 0.36),
          );
          box(m + i, y, 1, 132 - y, rock);
          box(m + i, y + N(5), 1, 4 + N(45), i < 0 ? "#ffefbb29" : "#102f401e");
          if (N(7) === 0) box(m + i, y - 2, 2, 4, rock);
        }
      }
    let fog = ctx.createLinearGradient(0, 38 + j * 18, 0, 106 + j * 8);
    fog.addColorStop(0, "#ffffff00");
    fog.addColorStop(1, C("#f4edd5", "#789baf"));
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
  hall(house, path(house) - 3, 15, Math.min(2, tier(0)));
  hall(books, path(books) - 2, 25, tier(3));
  hall(lab, path(lab) - 3, 15, Math.min(2, tier(4)));
  if (land?.kind === "妖族")
    for (let i = 0; i < 6; i++)
      pine(books - 43 + i * 16, path(books) - 39, 13 + (i % 3) * 4, false);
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
  if (tier(2) > 1) {
    box(water - 14, path(water) - 7, 30, 4, ink);
    box(water - 14, path(water) - 7, 30, 1, lit);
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
