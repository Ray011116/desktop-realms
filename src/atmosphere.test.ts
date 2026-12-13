import { it, expect } from "vitest";
import { passage, thought, weather } from "./atmosphere";
import type { View } from "./model";
it("shares deterministic weather, respects rain and the off switch", () => {
  const v = {
    prefs: { weather: true },
    world: {
      tick: 0,
      state: { land: { kind: "王都", seed: 7102, boon_until: 0 } },
    },
  } as View;
  const climate = new Set<string>();
  for (let i = 0; i < 2400; i += 30) {
    v.world!.tick = i;
    climate.add(weather(v));
    expect(weather(v)).toEqual(weather({ ...v, fantasy: true }));
  }
  expect(climate.size).toBe(6);
  v.world!.state.land!.boon_until = 3000;
  expect(weather(v)).toBe("细雨");
  v.prefs.weather = false;
  expect(weather(v)).toBe("晴");
});
it("gives each setting distinct skies and leaves most of the sky empty", () => {
  for (const fantasy of [true, false]) {
    const sky = Array.from(
      { length: 288 },
      (_, i) => passage(fantasy, 7102, i)?.kind,
    ).filter(Boolean);
    expect(sky).toHaveLength(36);
    expect(new Set(sky)).toEqual(
      new Set(
        fantasy
          ? ["流星雨", "浮空船", "星翼龙"]
          : ["流星雨", "仙鹤群", "渡云舟"],
      ),
    );
  }
});
it("grounds speech in a recognized current action", () => {
  expect(thought("出发", 0, "落雪")).toContain("雪");
  expect(thought("炼丹", 0, "晴")).toContain("炉");
  expect(thought("未知", 1, "晴")).toBe("");
});
