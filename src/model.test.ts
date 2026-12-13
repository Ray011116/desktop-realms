import { describe, it, expect } from "vitest";
import { frameRate, night, sceneWidth, type View } from "./model";
const example: View = {
  prefs: {
    highlights: true,
    bubbles: true,
    weather: true,
    wonders: true,
    tour: true,
    dwell: 12,
    broadcast: true,
    anchor: 320,
    height: 16,
    onTop: true,
    lowPower: false,
    hideFullscreen: true,
    light: "auto",
    monitor: "",
  },
  hidden: false,
  paused: false,
  panelOpen: true,
  speed: 1,
  revision: 0,
  layout: {
    screens: [],
    height: 166,
    width: 1920,
    activeMonitor: "",
    fullscreen: false,
  },
};
describe("light", () => {
  it("matches local daylight", () => {
    expect([0, 5, 6, 17, 18, 23].map((h) => night("auto", h))).toEqual([
      true,
      true,
      false,
      false,
      true,
      true,
    ]);
    expect(night("night", 12)).toBe(true);
    expect(night("day", 0)).toBe(false);
  });
});
describe("rendering budget", () => {
  it("stops only the hidden view", () => {
    expect(frameRate({ ...example, panelOpen: false }, false)).toBe(0);
    expect(frameRate({ ...example, panelOpen: false }, true)).toBe(8);
    expect(frameRate({ ...example, hidden: true }, true)).toBe(0);
    expect(frameRate({ ...example, hidden: true }, false)).toBe(24);
    expect(
      frameRate(
        { ...example, layout: { ...example.layout, fullscreen: true } },
        true,
      ),
    ).toBe(0);
  });
  it("pauses both views and reduces animation rate independently", () => {
    for (const overlay of [true, false]) {
      expect(frameRate({ ...example, paused: true }, overlay)).toBe(0);
      expect(
        frameRate(
          { ...example, prefs: { ...example.prefs, lowPower: true } },
          overlay,
        ),
      ).toBe(overlay ? 3 : 8);
      expect(frameRate({ ...example, interactive: true }, overlay)).toBe(24);
    }
  });
  it("preserves aspect ratio and bounds allocation during resize", () => {
    expect(sceneWidth(1920, 166)).toBe(1527);
    expect(sceneWidth(0, 0)).toBe(1);
    expect(sceneWidth(5120, 1)).toBe(5000);
  });
});
