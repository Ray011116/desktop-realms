import { it, expect } from "vitest";
import { journalEntries } from "./history";
const events = [1, 2, 3, 4].map((tick) => ({
  tick,
  who: tick % 2,
  site: tick <= 2 ? 141 : 504,
  milestone: false,
  text: "行动",
}));
const milestones = [
  { tick: 3, who: 0, site: 410, milestone: true, text: "晋层" },
];
it("收起前及重开后的活动不混入回顾", () => {
  expect(
    journalEntries(events, milestones, null, "", "away", [1, 3]).map(
      (e) => e.tick,
    ),
  ).toEqual([3, 3, 2]);
  expect(journalEntries(events, milestones, 0, "灵田", "away", [1, 3])).toEqual(
    [events[1]],
  );
});
it("时间线按最近优先，筛选不改原始历史", () => {
  expect(
    journalEntries(events, milestones, null, "云台", "recent", null).map(
      (e) => e.tick,
    ),
  ).toEqual([4, 3]);
  expect(
    journalEntries(events, milestones, 0, "药庐", "milestones", null),
  ).toEqual(milestones);
  expect(events[0].tick).toBe(1);
});
