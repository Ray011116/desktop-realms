import type { Entry, View } from "./model";
import { places } from "./camera";
export const nearestSite = (x: number) =>
  places.reduce((a, b) => (Math.abs(a.x - x) < Math.abs(b.x - x) ? a : b));
export function journalEntries(
  events: Entry[],
  milestones: Entry[],
  person: number | null,
  location: string,
  mode: "recent" | "milestones" | "away",
  away: View["away"],
) {
  const source =
    mode === "milestones"
      ? milestones
      : [...milestones, ...events].sort((a, b) => b.tick - a.tick);
  return source.filter(
    (e) =>
      (person === null || person === e.who) &&
      (!location || nearestSite(e.site).name === location) &&
      (mode !== "away" || (away && e.tick > away[0] && e.tick <= away[1])),
  );
}
