export type Light = "day" | "night" | "auto";
export interface Preferences {
  highlights: boolean;
  bubbles: boolean;
  weather: boolean;
  wonders: boolean;
  tour: boolean;
  dwell: number;
  broadcast: boolean;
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
  owner: number | null;
  population: number;
  since: number;
  former: string[];
  era: number;
  lean: number;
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
  house?: {
    founder: number;
    name: string;
    generation: number;
    predecessor: number;
    previous: string;
    guardian: number;
    elder: string;
  };
  wish?: {
    temperament: string;
    goal: string;
    progress: number;
    limit: number;
    fulfilled: number;
  };
  office: string;
  mentor: number;
  years: number;
  path: string[];
  pouch: number;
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
export type Command = (cmd: string, value?: number, target?: number) => void;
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
  return d.founded ? rankNames[d.life?.stage ?? 0] : "炼气" + d.level + "层";
}
export const rankNames = [
  "筑基",
  "结丹",
  "元婴",
  "化神",
  "炼虚",
  "合体",
  "大乘",
  "真仙",
];
export const dormant = (l?: Land) => l?.kind === "荒野" || l?.kind === "遗址";
export function landmarks(l?: Land) {
  if (!l || !dormant(l)) return l?.sites;
  return l.sites.map((s, i) => ({
    ...s,
    name:
      l.kind === "遗址"
        ? s.name + "遗迹"
        : ["松林", "草坡", "涧水", "断崖", "洞口", "灵脉"][i],
  }));
}
export type Guild = {
  danger: number;
  bonus: number;
  omen: boolean;
  alumni: {
    uid: number;
    name: string;
    years: number;
    job: string;
    runs: number;
    heir: string;
    tick: number;
  }[];
  pairs: number[][];
  gold: number;
  renown: number;
  pacts: number;
  reason: string;
  success: boolean;
  odds: number;
  party: number[];
  quest: number;
  names: string[];
  members: {
    retires: number;
    gift: string;
    primary: number;
    second: number | null;
    experience: number;
    fatigue: number;
    runs: number;
    mentor: number | null;
  }[];
};
export interface View {
  leagues?: [number | null, number][];
  closeup?: { cue: string; uid: number | null; x: number } | null;
  tourSite?: number | null;
  bulletin?: {
    region: number;
    uid?: number | null;
    source: string;
    kind: string;
    tick: number;
    text: string;
  } | null;
  fantasy?: boolean;
  quest?: string;
  links?: { uid: number; region: number; name: string }[];
  points?: { id: number; tick: number; label: string }[];
  watching?: number[];
  watches?: {
    region: number;
    uid: number;
    name: string;
    home: string;
    since: number;
    end: string | null;
    entries: { tick: number; region: number; text: string }[];
  }[];
  school?: number | null;
  ranks?: {
    names: string[];
    need: number[];
    span: number[];
    years: number[];
    cost: number[];
  };
  history?: { tick: number; region: number; text: string }[];
  interactive?: boolean;
  shortcut?: string;
  region?: number;
  desktopArea?: number;
  seed?: number;
  role?: string;
  slots?: number[];
  map?: Land[];
  accords?: {
    a: number;
    b: number;
    score: number;
    label: string;
    tick: number;
    news: string;
  }[];
  trips?: Journey[];
  notices?: { tick: number; region: number; text: string }[];
  world?: {
    tick: number;
    state: {
      banner?: {
        leader: number | null;
        since: number;
        power: number;
        tension: number;
        transfers: number;
        last: string;
      };
      market?: {
        stock: number[];
        price: number[];
        specialty: number;
        treasury: number;
        shortage: number;
        deliveries: number;
        log: [number, string][];
      };
      tales?: {
        uid: number;
        actor: string;
        topic: string;
        start: number;
        turns: [number, string][];
        finished: boolean;
      }[];
      danger?: number;
      quest?: number;
      guild?: Guild;
      chief?: number;
      bonds?: {
        a: number;
        b: number;
        label: string;
        score: number;
        since: number;
      }[];
      land?: Land;
      retired?: {
        uid: number;
        name: string;
        age: number;
        master: string;
        cause?: string;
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
  if (overlay && !state.interactive) return state.prefs.lowPower ? 3 : 8;
  return state.prefs.lowPower ? 8 : 24;
}
export function sceneWidth(width: number, height: number) {
  return Math.min(
    5000,
    Math.max(1, Math.round((132 * width) / Math.max(1, height))),
  );
}
