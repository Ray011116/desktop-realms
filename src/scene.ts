import { CanvasRenderer, Container, Sprite, Texture } from "pixi.js";
// Pixi's CSP-compatible implementation replaces dynamic code generation.
import "pixi.js/unsafe-eval";
import { robes, dormant } from "./model";
import { landscape, paper, path } from "./paint";
import { starland, town, traveler } from "./starland";
import { frameRate, night, sceneWidth, type View } from "./model";
import { type Camera, type Focus, cameraOffset, flightHeight } from "./camera";
import { atmosphere, speech, weather } from "./atmosphere";

export function disciple(look: number, step: number) {
  const { canvas, box, oval } = paper(21, 24);
  const i = look < 5 ? look : Math.floor(look / 9) % 5;
  const robe = robes[look % robes.length],
    ink = "#162f36";
  const y = 22 - (step === 1 ? 1 : 0);
  for (const side of [-1, 1]) box(9 + side * (step + 1), 20, 2, 3, ink);
  box(6, y - 9, 9, 8, ink);
  box(7, y - 9, 7, 7, robe);
  box(7, y - 8, 2, 3, "#fff1c2");
  box(10, y - 6, 2, 4, "#ffe7bf");
  box(5, y - 9, 3, 5, robe);
  box(13, y - 9, 3, 5, robe);
  box(6, y - 5, 9, 1, ink);
  box(5, y - 17, 10, 8, ink);
  box(7, y - 18, 7, 10, ink);
  box(7, y - 14, 8, 5, "#ffd599");
  for (const x of [9, 13]) box(x, y - 13, 1, 2, ink);
  for (const x of [8, 14]) box(x, y - 11, 1, 1, "#fc9068");
  box(11, y - 10, 1, 1, "#ae6244");
  box(8, y - 21, 4, 3, ink);
  box(7, y - 18, 7, 1, robe);
  if (i === 0) {
    oval(10, y - 16, 8, 1, "#b76a35");
    oval(10, y - 18, 5, 2, "#efbc65");
  }
  if (i === 1 || i === 3) {
    box(4, y - 14, 2, 9, ink);
    box(2, y - 17, 5, 1, robe);
  }
  if (i === 2) {
    box(3, y - 10, 4, 8, "#8e512c");
    box(2, y - 10, 5, 2, "#dfaa6d");
    box(3, y - 13, 2, 3, "#75a750");
  }
  if (i === 4) box(12, y - 17, 3, 2, "#ffe98a");
  return canvas;
}

function sprite(canvas: HTMLCanvasElement) {
  const tex = Texture.from(canvas, true);
  tex.source.scaleMode = "nearest";
  return new Sprite(tex);
}

function stageFor(
  viewport: number,
  dark: boolean,
  overlay: boolean,
  initial: View["world"],
) {
  const width = viewport + 640;
  const stage = new Container();
  const center = Math.round(width / 2) - 320;
  const land = initial?.state.land;
  const fantasy = starland(land);
  stage.addChild(
    sprite(
      fantasy
        ? town(width, dark, overlay, land!)
        : landscape(width, dark, overlay, land),
    ),
  );
  const { canvas, ctx, box, line, oval } = paper(width, 132);
  const fx = stage.addChild(sprite(canvas));
  const people = Array.from(
    { length: initial?.state.disciples.length ?? 5 },
    (_, i) => {
      const l = initial?.state.disciples[i]?.life;
      const frames = [0, 1, 2].map((s) =>
        sprite(
          fantasy && l
            ? traveler(l.appearance, l.duty, l.nature, s, l.merit >= 18)
            : disciple(l?.appearance ?? i, s),
        ),
      );
      frames.forEach((p) => {
        p.anchor.set(0.5, 1);
        stage.addChild(p);
      });
      return frames;
    },
  );
  const ink = "#142f36";
  function draw(
    t: number,
    world: View["world"],
    progress: number,
    camera: Camera,
    low: boolean,
    fair: boolean,
  ) {
    let focus = camera.center;
    let focusLift = 0;
    const hits: Focus[] = [];
    ctx.clearRect(0, 0, width, 132);
    // Calendar particles share the scene clock and stop with the renderer.
    const season = Math.floor((world?.tick ?? 0) / 60) % 4;
    const shades = ["#ffbdc5", "#dbffa1", "#f9a242", "#f5ffff"];
    const height = season === 1 ? 34 : 104;
    for (let k = 0; fair && k < Math.min(low ? 8 : 28, width / 52); k++) {
      const x =
        (k * 139 + Math.sin(t + k) * 6 + t * (season === 3 ? 3 : 7)) % width;
      const y = (k * 433 + t * (season === 1 ? 4 : 9)) % height;
      box(
        x,
        season === 1 ? 90 - y : y,
        season === 1 ? 1 : 2,
        season === 3 ? 2 : 1,
        shades[season],
      );
      if (season === 0 || season === 2) box(x + 1, y + 1, 1, 1, shades[season]);
    }
    for (let j = 0; j < Math.min(low ? 4 : 12, width / 135); j++) {
      const x = ((j * 148 + t * (2 + j * 0.41)) % (width + 172)) - 100,
        y = 54 + (j % 5) * 8;
      oval(x, y, 45, 1, dark ? "#aeccd740" : "#fffbde82");
      oval(x + 16, y - 2, 16, 1, dark ? "#aeccd740" : "#fffbde82");
    }
    for (let i = 0; i < 3; i++) {
      const x = ((t * 10 + i * 14 + width * 0.3) % (width + 100)) - 48,
        y = 23 + Math.round(5 * Math.sin(x / 39)) + (i % 2) * 5;
      const k = Math.round(3 * Math.sin(t * 4 + i));
      line(x - 5, y + k, x, y, ink);
      line(x, y, x + 5, y + k, ink);
      box(x - 1, y, 4, 1, "#fffbda");
    }
    ctx.save();
    ctx.translate(center, 0);
    const lots = world?.state.land?.sites;
    const chimney = lots?.[4].x ?? 398,
      spring = lots?.[2].x ?? 226;
    const land = world?.state.land;
    const danger = world?.state.guild?.danger ?? world?.state.danger ?? 0;
    const mission = world?.state.guild?.quest ?? world?.state.quest;
    if (fantasy && (land?.kind === "龙岭" || mission === 5)) {
      const x = Math.round((t * 16 + 345) % 750) - 45,
        y = Math.round(22 + Math.sin(t * 1.7) * 5);
      // The far wing beats behind the banked body. The tail follows a slower arc.
      for (const side of [-1, 1]) {
        const lift = 12 + side * 4 + Math.sin(t * 4 + side * 0.4) * 8;
        for (let j = 0; j < 19; j++) {
          const h = lift * Math.sin((j / 18) * Math.PI * 0.72);
          box(
            x - j + side * 3,
            y - h,
            1,
            Math.max(1, h * (1 - j / 19) + 3),
            side === 1 ? "#793a42" : "#462d49",
          );
        }
        line(x + side * 3, y, x - 14 + side * 3, y - lift, "#362541", 2);
      }
      oval(x, y, 12, 4, "#37213a");
      line(x + 7, y, x + 13, y - 7, "#37213a", 3);
      box(x + 12, y - 8, 9, 5, "#37213a");
      box(x + 16, y - 7, 2, 1, "#ffcf72");
      line(x + 13, y - 7, x + 9, y - 12, "#37213a", 2);
      for (let i = 0; i < 27; i++)
        box(
          x - 8 - i,
          y + Math.sin(t * 3 - i / 6) * i * 0.22,
          2,
          3 - Math.floor(i / 10),
          "#37213a",
        );
    }
    if (fantasy && (danger >= 7 || mission === 4)) {
      for (let i = 0; i < 3; i++) {
        const x = 535 + i * 24 + Math.round(Math.cos(t * 2 + i) * 7),
          y = path(x) - 6;
        oval(x, y, 7, 4, "#483652");
        box(x - 7, y - 8, 6, 6, "#483652");
        box(x - 6, y - 6, 2, 1, "#f7bd62");
        for (const k of [-1, 1])
          box(x + k * 4, y, 2, 5 + Math.sin(t * 8 + i + k), "#37213a");
      }
    }
    // Outer disciples are a bounded visual sample of the annual census.
    const extra = Math.max(0, (land?.population ?? 0) - people.length);
    const walkers = extra ? Math.min(14, Math.ceil(Math.sqrt(extra) * 0.7)) : 0;
    for (let j = 0; j < walkers; j++) {
      const phase =
        (t * (3 + (j % 4)) + j * 137 + ((land?.seed ?? 0) % 640)) % 1200;
      const x = Math.round(20 + Math.min(phase, 1200 - phase)),
        y = path(x) - 3 - (j % 3) * 2;
      box(x - 3, y - 7, 6, 7, ink);
      box(x - 2, y - 6, 4, 5, robes[(j + (land?.seed ?? 0)) % robes.length]);
      box(x - 3, y - 13, 6, 6, ink);
      box(x - 2, y - 10, 4, 3, "#ebc094");
      box(x - 2, y - 9, 1, 1, ink);
      box(x + 1, y - 9, 1, 1, ink);
      box(x - 1, y - 15, 3, 3, ink);
      box(x - 2 + (Math.floor(phase) % 2), y, 2, 1, ink);
    }
    if (!dormant(land))
      for (let i = 0; i < 8; i++) {
        const f = (i * 4 + t * 5) % 32;
        box(
          chimney + 9 + f * 0.32 + Math.sin(f / 5) * 2,
          path(chimney) - 26 - ((lots?.[4].tier ?? 1) - 1) * 16 - f,
          3 + f * 0.24,
          2,
          "#ffffff66",
        );
      }
    if (!fantasy)
      for (const x of [spring - 4]) {
        const y = path(x) + 3;
        const flow = world?.state.spring ?? 3;
        const span = flow * 3 + 2;
        box(x - 1, y, span + 2, 48, "#527e85");
        if (flow > 0) box(x + 1, y, flow + 1, 48, "#bce0da");
        for (let j = 0; j < flow * 6; j++)
          box(
            x + ((j * 7) % span),
            y + ((j * 13 + t * 19) % 40),
            1,
            5,
            "#effce4aa",
          );
      }
    if (dark)
      for (let i = 0; i < Math.min(low ? 16 : 58, width / 17); i++) {
        const x = ((i * 137 + Math.sin(t + i) * 6) % width) - center;
        box(x, path(x) - 9 + Math.sin(t + i * 0.2) * 8, 1, 1, "#ffdb84");
      }
    ctx.restore();
    fx.texture.source.update();
    // Browser-only preview paths. In Tauri, both windows follow the same Rust clock.
    const routes = [
      [124, 35],
      [234, 54],
      [335, 62],
      [460, 28],
      [548, 44],
    ];
    people.forEach((frames, i) => {
      const phase = t * (0.16 + i * 0.019) + i * 1.7;
      const d = world?.state.disciples[i];
      if (d?.life?.away) {
        frames.forEach((p) => (p.visible = false));
        hits.push({ x: -1000, y: -1000 });
        return;
      }
      const dx = d ? d.target - d.x : 0;
      const speed = !fantasy
        ? 8
        : d?.task === "集结"
          ? 100
          : d?.task === "出发" || d?.task === "归队"
            ? 64
            : 18;
      const x = Math.round(
        d
          ? d.x + Math.max(-speed, Math.min(speed, dx)) * progress
          : routes[i][0] + Math.sin(phase) * routes[i][1],
      );
      const walking = d ? dx !== 0 : Math.abs(Math.cos(phase)) > 0.23;
      if (d?.life && world && d.life.omen_until > world.tick) {
        const top = path(x) - 62;
        for (let j = -2; j < 3; j++)
          oval(
            center + x + j * 9,
            top + Math.round(Math.sin(t + j)),
            14,
            4,
            "#566079d9",
          );
        line(center + x, top, center + x - 6, top + 11, "#fff5a5", 2);
        line(center + x - 6, top + 11, center + x + 3, top + 11, "#fff5a5", 2);
        line(center + x + 3, top + 11, center + x - 4, top + 25, "#fff5a5", 2);
      }
      const stageLevel = d?.life?.stage ?? 0;
      const lift = d
        ? Math.round(
            flightHeight(
              stageLevel,
              d.origin == null ? 28 : Math.abs(x - d.origin),
              Math.abs(d.target - x),
            ),
          )
        : 0;
      const f = walking && lift < 3 ? Math.round(1 + Math.cos(t * 9 + i)) : 0;
      frames.forEach((p, j) => (p.visible = j === f));
      const actor = frames[f];
      actor.scale.x = (d ? dx : Math.cos(phase)) >= 0 ? 1 : -1;
      const seated = d && !walking && (d.task === "打坐" || d.task === "闭关");
      const foot = path(x) + (seated ? -6 : 2) - lift;
      const tint = [
        "#93fff1",
        "#ffe078",
        "#e9b8ff",
        "#73ffcf",
        "#8ecbff",
        "#ff9561",
        "#fff2a7",
        "#ffffff",
      ][stageLevel];
      if (d?.founded || (!walking && d?.task === "闭关")) {
        for (let j = 0; j < 6; j++)
          box(
            center + x + Math.sin(j * 3 + t) * 9,
            foot - ((j * 7 + t * 9) % 24),
            1,
            2,
            tint,
          );
      }
      actor.scale.y = seated
        ? 0.8
        : fantasy && d?.life?.nature === "半身人"
          ? 0.83
          : 1;
      if (fantasy && d && ["集结", "出发", "归队"].includes(d.task)) {
        oval(center + x, foot - 1, 10, 2, "#ffcf64b0");
        box(center + x - 8, foot - 1, 17, 1, "#fff7c1");
      }
      actor.position.set(center + x, foot);
      hits.push({ x, y: actor.y - 11 });
      if (stageLevel) {
        const cx = center + x,
          dir = dx < 0 ? -1 : 1;
        // Aura and slipstream stay in world coordinates, behind the character.
        const radius = stageLevel >= 2 ? 13 : 10;
        if (stageLevel >= 3) {
          // Spirit fire, void gates, law wheel, lotus and immortal sun.
          const cy = foot - 13;
          if (stageLevel === 3)
            for (const k of [-1, 1]) {
              const py = cy + Math.round(Math.sin(3 * t + k) * 3);
              oval(cx + k * 15, py, 2, 3, tint);
              box(cx + k * 15, py - 6, 1, 5, "#e4fff8");
            }
          if (stageLevel === 4) {
            for (const k of [-1, 1]) {
              line(cx + k * 16, cy - 10, cx + k * 10, cy + 12, tint, 2);
              line(cx + k * 12, cy - 6, cx + k * 7, cy + 13, "#e0faff");
            }
          }
          if (stageLevel === 5)
            for (let j = 0; j < 8; j++) {
              const a = (j * Math.PI) / 4 + t * 0.5;
              box(
                cx + Math.sin(a) * 16 - 1,
                cy + Math.cos(a) * 16 - 1,
                3,
                3,
                tint,
              );
            }
          if (stageLevel === 6)
            for (let k = -3; k <= 3; k++) {
              line(
                cx + k * 2,
                foot + 3,
                cx + k * 5,
                foot - Math.abs(k) * 3,
                tint,
                2,
              );
              box(cx + k * 5, foot - Math.abs(k) * 3, 2, 2, "#fff");
            }
          if (stageLevel === 7) {
            oval(cx, cy, 19, 19, "#fff4ba50");
            for (let k = 0; k < 12; k++) {
              const a = (k * Math.PI) / 6 + t * 0.3;
              line(
                cx + Math.sin(a) * 15,
                cy + Math.cos(a) * 15,
                cx + Math.sin(a) * 20,
                cy + Math.cos(a) * 20,
                "#ffe492",
                2,
              );
            }
          }
        }
        for (let j = 0; j < 48; j++) {
          let a = (j * Math.PI) / 24;
          box(
            cx + Math.cos(a) * radius,
            foot - 13 + Math.sin(a) * radius,
            1,
            1,
            j % 6 === 0 ? "#fffbe3" : tint + "b0",
          );
        }
        if (lift >= 3) {
          oval(cx, path(x), 8, 1, "#20263260");
          for (let j = 0; j < 3; j++) {
            const length = 12 + Math.round(4 * Math.cos(5 * t + j)) + j * 6;
            line(
              cx - dir * 7,
              foot - j * 3,
              cx - dir * length,
              foot - j * 2 + 2,
              tint + "bb",
            );
          }
          if (stageLevel === 1) {
            line(cx - 13 * dir, foot + 2, cx + 13 * dir, foot, ink, 2);
            line(cx - 9 * dir, foot + 1, cx + 15 * dir, foot - 1, "#fffbe3");
            box(cx - 8 * dir, foot - 1, 2, 6, tint);
          } else {
            for (let k = -2; k <= 2; k++)
              oval(
                cx + k * 5,
                foot + 1,
                5,
                3 - Math.abs(k),
                k % 2 ? tint : "#fff7fc",
              );
          }
        }
      }
      if (camera.track === i) {
        focus = x;
        focusLift = lift;
        const y = actor.y - 29;
        for (let j = 0; j < 4; j++)
          box(center + x - 3 + j, y + j, 7 - j * 2, 1, "#f8ce57");
      }
    });
    const offset = cameraOffset(
      viewport,
      focus,
      camera.zoom,
      path(focus),
      focusLift,
    );
    stage.scale.set(camera.zoom);
    stage.position.set(offset.x - center * camera.zoom, offset.y);
    return hits.map((p) => ({
      x: p.x * camera.zoom + offset.x,
      y: p.y * camera.zoom + offset.y,
    }));
  }
  return { stage, draw };
}

export async function createScene(
  canvas: HTMLCanvasElement,
  overlay: boolean,
  initial: View,
  initialCamera: Camera,
  bubble?: HTMLSpanElement,
) {
  const renderer = new CanvasRenderer();
  await renderer.init({
    canvas,
    width: 1,
    height: 132,
    backgroundAlpha: 0,
    antialias: false,
    roundPixels: true,
  });
  let scene: ReturnType<typeof stageFor> | undefined;
  const skyLayer = atmosphere(canvas),
    talk = bubble ? speech(bubble) : undefined;
  let cssWidth = canvas.clientWidth,
    cssHeight = canvas.clientHeight;
  let key = "",
    t = 0,
    last = performance.now(),
    tickStart = last,
    timer: number | undefined,
    camera = initialCamera,
    hits: Focus[] = [],
    state = initial;
  let drift: { from: number; start: number } | undefined;
  function tick() {
    window.clearTimeout(timer);
    timer = undefined;
    if (
      document.hidden ||
      (overlay && (state.hidden || state.layout.fullscreen))
    )
      return;
    const now = performance.now();
    const fps = frameRate(state, overlay);
    if (fps) t += Math.min(0.5, (now - last) / 1000);
    last = now;
    const width = sceneWidth(cssWidth, cssHeight);
    const dark = night(state.prefs.light, new Date().getHours());
    const land = state.world?.state.land;
    const next = [
      width,
      dark,
      land?.seed,
      land?.kind,
      land?.era,
      land?.sites.map((s) => s.tier).join(""),
      state.world?.state.disciples
        .map(
          (d) =>
            d.life?.appearance +
            "." +
            Number(starland(land) && (d.life?.merit ?? 0) >= 18),
        )
        .join("/"),
    ].join(":");
    if (!scene || key !== next) {
      scene?.stage.destroy({
        children: true,
        texture: true,
        textureSource: true,
      });
      if (canvas.width !== width) renderer.resize(width, 132);
      scene = stageFor(width, dark, overlay, state.world);
      key = next;
    }
    let frame = camera;
    if (drift) {
      const u = Math.min(1, (now - drift.start) / 1600);
      const curve = u * u * (3 - 2 * u);
      frame = {
        ...camera,
        center: drift.from + (camera.center - drift.from) * curve,
      };
      if (u >= 1) drift = undefined;
    }
    const climate = weather(state);
    hits = scene.draw(
      t,
      state.world,
      Math.min(1, ((now - tickStart) * state.speed) / 1000),
      frame,
      state.prefs.lowPower,
      state.prefs.weather && climate === "晴",
    );
    renderer.render(scene.stage);
    skyLayer(state, t, climate);
    talk?.(state, t, frame, hits, width, cssWidth, cssHeight, climate, overlay);
    if (!canvas.dataset.ready) canvas.dataset.ready = "true";
    if (fps) timer = window.setTimeout(tick, 1000 / fps);
  }
  const resize = new ResizeObserver(([entry]) => {
    cssWidth = entry.contentRect.width;
    cssHeight = entry.contentRect.height;
    tick();
  });
  resize.observe(canvas);
  document.addEventListener("visibilitychange", tick);
  tick();
  return {
    hit(x: number, y: number) {
      return hits.findIndex(
        (p) =>
          Math.abs(x - p.x) <= 10 * camera.zoom &&
          Math.abs(y - p.y) <= 13 * camera.zoom,
      );
    },
    update(v: View, nextCamera: Camera) {
      if (
        !overlay ||
        v.region !== state.region ||
        v.seed !== state.seed ||
        v.fantasy !== state.fantasy ||
        !v.prefs.tour ||
        v.interactive ||
        v.prefs.lowPower ||
        !frameRate(v, overlay) ||
        v.tourSite == null
      ) {
        drift = undefined;
      } else if (state.tourSite != null && state.tourSite !== v.tourSite) {
        drift = { from: camera.center, start: performance.now() };
      }
      if (v.world?.tick !== state.world?.tick) tickStart = performance.now();
      const defer =
        timer !== undefined &&
        frameRate(v, overlay) === frameRate(state, overlay) &&
        v.region === state.region &&
        v.seed === state.seed &&
        v.prefs.light === state.prefs.light;
      state = v;
      const moved =
        nextCamera.zoom !== camera.zoom ||
        (nextCamera.track === null && nextCamera.center !== camera.center) ||
        nextCamera.track !== camera.track;
      camera = nextCamera;
      if (defer && !moved) return;
      tick();
    },
    destroy() {
      window.clearTimeout(timer);
      resize.disconnect();
      document.removeEventListener("visibilitychange", tick);
      scene?.stage.destroy({
        children: true,
        texture: true,
        textureSource: true,
      });
      renderer.destroy(false);
    },
  };
}
