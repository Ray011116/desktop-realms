export type Light = "day" | "night" | "auto";
export interface Preferences {
  anchor: number;
  monitor: string;
  height: number;
  onTop: boolean;
  lowPower: boolean;
  hideFullscreen: boolean;
  light: Light;
}
export type Entry = {
  actor?: string;
  uid?: number;
  tick: number;
  who: number;
  site: number;
  text: string;
  milestone: boolean;
};
export type Site = {
  kind: string;
  name: string;
  x: number;
  tier: number;
  built: number;
};
export type Land = {
  seed: number;
  kind: string;
  name: string;
  sites: Site[];
  renown: number;
  policy: string;
  ties: number;
  boon_until: number;
};
export type Life = {
  duty: number;
  omen_until: number;
  uid: number;
  age: number;
  talent: number;
  appearance: number;
  master: string;
  method: string;
  stage: number;
  merit: number;
  away: boolean;
  relic: string;
  nature: string;
};
export type Journey = {
  source: number;
  destination: number;
  name: string;
  who: number;
  depart: number;
  arrival: number;
  back: number;
  arrived: boolean;
};
export type Command = (cmd: string, value?: number) => void;
export const robes = [
  "#d95133",
  "#378d95",
  "#eca444",
  "#9164a9",
  "#8db568",
  "#5575af",
  "#c37b97",
  "#966944",
  "#40705b",
];
export function rank(d: { founded: boolean; level: number; life?: Life }) {
  return d.life?.stage === 2
    ? "元婴"
    : d.life?.stage === 1
      ? "金丹"
      : d.founded
        ? "筑基"
        : "炼气" + d.level + "层";
}
export interface View {
  interactive?: boolean;
  shortcut?: string;
  region?: number;
  desktopArea?: number;
  seed?: number;
  role?: string;
  slots?: number[];
  map?: Land[];
  trips?: Journey[];
  notices?: { tick: number; region: number; text: string }[];
  world?: {
    tick: number;
    state: {
      land?: Land;
      retired?: {
        uid: number;
        name: string;
        age: number;
        master: string;
        heir: string;
        method: string;
        relic: string;
        tick: number;
      }[];
      disciples: {
        life?: Life;
        name: string;
        x: number;
        origin?: number | null;
        target: number;
        task: string;
        level: number;
        progress: number;
        energy: number;
        reason: string;
        founded: boolean;
      }[];
      events: Entry[];
      milestones: Entry[];
      water: number;
      spring: number;
      dry: boolean;
      herbs: number;
      pills: number;
    };
  };
  prefs: Preferences;
  hidden: boolean;
  paused: boolean;
  panelOpen: boolean;
  speed: number;
  away?: [number, number] | null;
  revision: number;
  layout: {
    screens: { id: string; width: number; height: number; primary: boolean }[];
    fullscreen: boolean;
    activeMonitor: string;
    height: number;
    width: number;
  };
}
export function night(light: Light, hour: number) {
  return light === "night" || (light === "auto" && (hour >= 18 || hour < 6));
}
export function frameRate(state: View, overlay: boolean) {
  if (
    state.paused ||
    (overlay ? state.hidden || state.layout.fullscreen : !state.panelOpen)
  )
    return 0;
  return state.prefs.lowPower ? 8 : 24;
}
export function sceneWidth(width: number, height: number) {
  return Math.min(
    5000,
    Math.max(1, Math.round((132 * width) / Math.max(1, height))),
  );
}
