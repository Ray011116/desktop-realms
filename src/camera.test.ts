import { describe, it, expect } from "vitest";
import { cameraOffset, home, locate, pan, wheel, flightHeight } from "./camera";
describe("青岚山取景", () => {
  it("金丹和元婴起落有过渡，三种倍率跟随均能看见头顶", () => {
    expect(flightHeight(0, 60, 60)).toBe(0);
    for (const stage of [1, 2]) {
      expect(flightHeight(stage, 0, 60)).toBe(0);
      expect(flightHeight(stage, 60, 0)).toBe(0);
      const lift = flightHeight(stage, 60, 60);
      expect(lift).toBeGreaterThan(flightHeight(stage, 12, 60));
      for (const ground of [82, 95, 112])
        for (const zoom of [1, 2, 3]) {
          const offset = cameraOffset(610, 320, zoom, ground, lift);
          const feet = (ground - lift) * zoom + offset.y;
          expect(feet - 30 * zoom).toBeGreaterThan(0);
          expect(feet).toBeLessThan(125);
        }
    }
  });
  it("任意缩放和宽度都将指定世界坐标投到窗口中心", () => {
    for (const w of [301, 640, 1531])
      for (const z of [1, 2, 3])
        for (const x of [0, 141, 320, 640]) {
          const offset = cameraOffset(w, x, z);
          expect(x * z + offset.x).toBe(Math.round(w / 2));
          expect(108 * z + offset.y).toBeLessThanOrEqual(116);
        }
  });
  it("手动平移解除跟随，缩放后按世界像素换算并限制边界", () => {
    expect(pan(120, 2, 80, 0.5)).toEqual({ center: 140, zoom: 2, track: null });
    expect(pan(120, 2, -800, 1).center).toBe(0);
    expect(locate(900).center).toBe(640);
    expect(home.center).toBe(320);
  });
  it("保留普通竖向滚动", () => {
    const base = { deltaX: 0, deltaY: 80, shiftKey: false, deltaMode: 0 };
    expect(wheel(base)).toBe(0);
    expect(wheel({ ...base, shiftKey: true })).toBe(80);
    expect(wheel({ ...base, deltaX: -125 })).toBe(-125);
  });
});
