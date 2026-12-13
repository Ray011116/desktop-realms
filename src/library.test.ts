import { expect, it } from "vitest";
import { recentStarts } from "./Library";
it("only suggests untouched short saves from the current library", () => {
  const slot = {
    seed: 1,
    tick: 20,
    name: "王都",
    watches: 0,
    points: 0,
    trashed: false,
  };
  expect(
    recentStarts(
      [
        slot,
        { ...slot, seed: 0 },
        { ...slot, seed: 2, tick: 21 },
        { ...slot, seed: 3, points: 1 },
        { ...slot, seed: 4, watches: 1 },
        { ...slot, seed: 5, trashed: true },
      ],
      0,
    ),
  ).toEqual([1]);
});
