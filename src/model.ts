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
  tick: number;
  who: number;
  site: number;
  text: string;
  milestone: boolean;
};
export interface View {
  world?: {
    tick: number;
    state: {
      disciples: {
        name: string;
        x: number;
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
