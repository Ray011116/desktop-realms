import type { View } from "./model";
import type { Focus, Camera } from "./camera";
import { brush } from "./paint";

export type Weather = "晴" | "细雨" | "雷雨" | "山雾" | "落雪" | "秋风";
export function weather(v: View): Weather {
  const w = v.world,
    land = w?.state.land;
  if (!w || !land || !v.prefs.weather) return "晴";
  if (land.boon_until > w.tick) return "细雨";
  const season = Math.floor(w.tick / 60) % 4;
  const n =
    (Math.imul(land.seed ^ Math.floor(w.tick / 30), 2654435761) >>> 0) % 12;
  if (n < 4) return "晴";
  if (season === 3 || (land.kind === "分峰" && season !== 1))
    return n === 4 ? "山雾" : "落雪";
  if (n < 6) return "山雾";
  if (season === 2) return "秋风";
  return season === 1 && n > 8 ? "雷雨" : "细雨";
}

const words: Record<string, string[]> = {
  采药: ["一株青芝就好。", "叶上还有露水。"],
  送药: ["药要趁新鲜！", "给药庐送去。"],
  取水: ["去看看泉眼。", "这一担得挑稳。"],
  浇田: ["药田等着水呢。", "先浇这一畦。"],
  打坐: ["静心，调息……", "听，松风。"],
  闭关: ["这一关，要稳。", "心无旁骛。"],
  研读: ["原来如此！", "再读一遍。"],
  炼丹: ["守好这炉火。", "丹香渐浓……"],
  小憩: ["容我歇一会儿。", "做个好梦。"],
  休整: ["先歇歇脚。", "来碗热汤！"],
  练习: ["再试一次！", "这招还得练。"],
  采购: ["行囊还缺什么？", "备好干粮。"],
  集结: ["队友到齐了吗？", "公会门前见！"],
  出发: ["跟紧我！", "出发啦！"],
  归队: ["看见城门了！", "回公会报到。"],
};
export function thought(task: string, index: number, sky: Weather) {
  if (
    index % 4 === 0 &&
    (task === "采购" || task === "出发" || task === "送药" || task === "采药")
  ) {
    if (sky === "细雨" || sky === "雷雨") return "雨天，路滑！";
    if (sky === "落雪") return "雪落在肩上了。";
    if (sky === "山雾") return "雾里慢些走。";
  }
  return words[task]?.[index % 2] ?? "";
}
// A single non-interactive label uses the renderer's already projected hit points.
export function speech(el: HTMLSpanElement) {
  let last = "",
    uid: number | undefined,
    task = "",
    text = "",
    pos = "";
  return (
    v: View,
    t: number,
    camera: Camera,
    hits: Focus[],
    width: number,
    cssWidth: number,
    cssHeight: number,
    sky: Weather,
    overlay: boolean,
  ) => {
    const cycle = Math.floor(t / 14);
    const people = v.world?.state.disciples;
    if (
      !people ||
      !v.prefs.bubbles ||
      (overlay && v.interactive) ||
      t % 14 >= 4.8
    ) {
      if (!el.hidden) el.hidden = true;
      return;
    }
    const key = [
      cycle,
      v.seed,
      v.fantasy,
      v.region,
      v.world?.state.land?.era,
      camera.track,
    ].join("/");
    const visible = (p: Focus) =>
      p.x > width * 0.09 &&
      p.x < width * 0.91 &&
      p.y > camera.zoom * 12 + 18 &&
      (!overlay ||
        ((p.x > width * 0.3 || p.y > camera.zoom * 12 + 60) &&
          (p.x < width * 0.55 || !v.bulletin)));
    if (last !== key) {
      last = key;
      uid = undefined;
      let best = Infinity;
      for (let i = 0; i < people.length; i++) {
        const d = people[i],
          p = hits[i];
        if (!d.life || !p || !visible(p) || !words[d.task]) continue;
        const score =
          i === camera.track
            ? -1
            : Math.abs(p.x - width / 2) / width +
              (((i + cycle * 5) % people.length) / people.length) * 0.32;
        if (score < best) {
          best = score;
          uid = d.life.uid;
          task = d.task;
          text = thought(task, cycle + uid, sky);
        }
      }
      el.textContent = text;
    }
    const i = people.findIndex((d) => d.life?.uid === uid);
    const point = hits[i];
    if (uid == null || !point || !visible(point) || people[i].task !== task) {
      if (!el.hidden) el.hidden = true;
      return;
    }
    const next =
      "translate(" +
      Math.round((point.x * cssWidth) / width) +
      "px," +
      Math.round(((point.y - camera.zoom * 12 - 4) * cssHeight) / 132) +
      "px) translate(-50%,-100%)";
    if (pos !== next) {
      el.style.transform = next;
      pos = next;
    }
    if (el.hidden) el.hidden = false;
  };
}

export function passage(fantasy: boolean, seed: number, time: number) {
  const clock = time + (seed % 13);
  const u = ((clock % 96) - 22) / 12;
  if (u < 0 || u >= 1) return null;
  const variant = (Math.floor(clock / 96) + seed) % 3;
  return {
    u,
    kind:
      variant === 0
        ? "流星雨"
        : fantasy
          ? variant === 1
            ? "浮空船"
            : "星翼龙"
          : variant === 1
            ? "仙鹤群"
            : "渡云舟",
  };
}
type Brush = ReturnType<typeof brush>;
function wonder(b: Brush, kind: string, u: number, width: number, t: number) {
  const { box, line, oval } = b;
  const x = Math.round((width + 148) * u) - 68,
    y = Math.round(37 + Math.sin(t * 1.4) * 4);
  const ink = "#26283e",
    gold = "#ffc866",
    light = "#ffefd0";
  if (kind === "流星雨") {
    for (let j = 0; j < 7; j++) {
      const f = u * 2.2 - j * 0.19;
      if (f < 0 || f > 1) continue;
      const a = width * (0.24 + ((j * 11) % 7) / 12) - 120 * f,
        h = f * 87 - 4;
      line(a, h, a + 40, h - 22, "#fea46180", 2);
      line(a, h, a + 24, h - 13, light);
      box(a - 3, h - 1, 7, 2, gold);
      box(a, h - 3, 1, 6, "#fff");
      box(a - 1, h - 1, 3, 3, "#ffffdd");
    }
  } else if (kind === "仙鹤群") {
    for (let i = 0; i < 5; i++) {
      const dx = x - i * 20,
        dy = y + (i % 2 ? 1 : -1) * i * 5;
      const wing = Math.round(Math.sin(t * 3.5 + i) * 9);
      line(dx - 11, dy + 2, dx, dy, ink);
      oval(dx, dy, 5, 2, ink);
      oval(dx, dy - 1, 4, 1, light);
      line(dx + 3, dy, dx + 8, dy - 4, light, 2);
      box(dx + 7, dy - 5, 3, 2, "#bb3827");
      box(dx + 10, dy - 4, 5, 1, ink);
      for (let j = 0; j < 10; j++) {
        const h = Math.round((wing * j) / 10);
        box(dx - j, dy + h - 2, 2, j < 6 ? 4 : 2, j > 6 ? ink : "#fff7df");
      }
    }
  } else if (kind === "星翼龙") {
    const beat = Math.sin(t * 3.8);
    for (let side = 0; side < 2; side++) {
      for (let j = 1; j <= 28; j++) {
        const top = -Math.round((14 + beat * 11) * Math.sin(j * 0.075));
        const bottom =
          -Math.round(((10 + beat * 10) * j) / 28) +
          Math.round(4 * Math.cos(j * 0.65));
        box(
          x - j + side * 8,
          y + top,
          1,
          Math.max(1, bottom - top + 4),
          side ? "#9471c1" : "#493f80",
        );
        box(x - j + side * 8, y + top, 1, 2, side ? light : "#5daebd");
      }
    }
    for (let j = 0; j < 46; j++) {
      const dy = y + Math.sin(j / 7 + t * 2) * j * 0.2;
      box(x - j, dy, 2, 4 - j / 14, ink);
      if (j % 5 === 0) box(x - j, dy - 2, 2, 2, "#73e8e9");
    }
    oval(x, y, 11, 4, ink);
    line(x + 5, y, x + 14, y - 9, ink, 4);
    box(x + 13, y - 10, 12, 6, ink);
    line(x + 16, y - 10, x + 10, y - 16, gold, 2);
    box(x + 18, y - 9, 3, 2, light);
    for (let i = 0; i < 8; i++)
      box(x - 20 - i * 6, y + Math.sin(i + t) * 12, 2, 2, gold);
  } else {
    if (kind === "浮空船") {
      oval(x, y - 7, 27, 13, ink);
      oval(x, y - 7, 25, 11, "#d67544");
      oval(x, y - 7, 16, 11, gold);
      oval(x, y - 7, 8, 11, light);
      for (const j of [-15, 15]) line(x + j, y + 2, x + j / 2, y + 13, ink);
      box(x - 18, y - 9, 36, 3, "#ad5936");
      box(x - 3, y - 11, 6, 7, ink);
      box(x - 1, y - 10, 2, 5, light);
    } else {
      box(x - 1, y - 22, 2, 35, ink);
      for (let i = 0; i < 23; i++) {
        box(
          x + 1,
          y - 18 + i,
          5 + i * 0.65,
          1,
          i % 6 === 0 ? "#86b8a6" : light,
        );
        box(
          x - 5 - i * 0.34,
          y - 14 + i,
          3 + i * 0.34,
          1,
          i % 5 === 0 ? "#396d74" : "#5aa598",
        );
      }
      line(x, y - 22, x - 14, y - 19, "#b44030", 2);
    }
    for (let j = 0; j < 7; j++)
      box(x - 19 + j, y + 10 + j, 38 - j * 2, 1, j === 1 ? gold : ink);
    for (let j = -12; j <= 12; j += 6) box(x + j, y + 13, 3, 2, gold);
    line(x - 20, y + 10, x - 25, y + 5, ink, 2);
    line(x + 17, y + 10, x + 22, y + 6, ink, 2);
    for (let j = 0; j < 6; j++)
      box(x - 32 - j * 6, y + 9 + Math.sin(j + t * 3) * 4, 4, 1, "#fce8a7");
  }
}
// Draw only in the visible viewport, with a fixed upper limit even on ultra-wide displays.
export function atmosphere(canvas: HTMLCanvasElement) {
  const b = brush(canvas);
  const { box, oval, ctx } = b;
  return (v: View, t: number, sky: Weather) => {
    const width = canvas.width,
      low = v.prefs.lowPower;
    const visit = v.prefs.wonders ? passage(!!v.fantasy, v.seed ?? 0, t) : null;
    if (sky === "晴" && !visit) return;
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    if (sky === "山雾") {
      for (let i = 0; i < (low ? 4 : 9); i++) {
        const x = ((i * 197 + t * 8) % (width + 210)) - 105;
        oval(x, 53 + (i % 4) * 10, 106, 5, "#d4ecf658");
        oval(x + 33, 56 + (i % 4) * 10, 68, 4, "#fbf5eb52");
      }
    } else if (sky !== "晴") {
      const storm = sky === "雷雨",
        snow = sky === "落雪",
        wind = sky === "秋风";
      if (storm) {
        for (let j = 0; j < (low ? 4 : 8); j++)
          oval(
            ((j * 171 + t * 6) % (width + 150)) - 75,
            17 + (j % 3) * 5,
            78,
            7,
            "#38466b99",
          );
        const f = t % 7;
        if (f < 0.56) {
          const x = width * 0.38;
          b.line(x, 18, x - 9, 33, "#fff2c1", 2);
          b.line(x - 9, 33, x + 2, 33, lightning);
          b.line(x + 2, 33, x - 14, 54, lightning, 2);
        }
      }
      const n = Math.min(low ? 18 : storm ? 80 : 52, Math.ceil(width / 12));
      for (let i = 0; i < n; i++) {
        const y =
          (i * 47 + t * (snow ? 16 : wind ? 12 : storm ? 104 : 73)) % 121;
        const x =
          (i * 181 +
            width +
            (snow ? Math.sin(i + t) * 8 : wind ? t * 36 : -y * 0.3)) %
          width;
        if (snow) box(x, y, 2, (i % 2) + 1, "#f6ffffe3");
        else if (wind) {
          box(x, y, 3, 1, i % 2 ? golden : "#db713c");
          box(x + 1, y + 1, 2, 1, "#b95134");
        } else {
          box(x, y, 1, 3, "#b1e1fde0");
          box(x - 1, y + 3, 1, storm ? 5 : 2, "#a0cbe3cc");
        }
      }
    }
    if (visit) wonder(b, visit.kind, visit.u, width, t);
    ctx.restore();
  };
}
const lightning = "#d7faff",
  golden = "#ffb947";
