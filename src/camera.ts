export type Camera = { center: number; zoom: number; track: number | null };
export type Focus = { x: number; y: number };
export const home: Camera = { center: 320, zoom: 1, track: null };
export const places = [
  { name: "居舍", x: 102 },
  { name: "灵田", x: 146 },
  { name: "清泉", x: 226 },
  { name: "经阁", x: 294 },
  { name: "药庐", x: 398 },
  { name: "云台", x: 506 },
];
export const limit = (x: number) => Math.max(0, Math.min(640, Math.round(x)));
export const locate = (center: number, zoom = 2): Camera => ({
  center: limit(center),
  zoom,
  track: null,
});
export function pan(x: number, zoom: number, delta: number, scale: number) {
  return locate(x + (delta * scale) / zoom, zoom);
}
export function cameraOffset(
  width: number,
  center: number,
  zoom: number,
  ground = 108,
) {
  return {
    x: Math.round(width / 2 - limit(center) * zoom),
    y: zoom === 1 ? 0 : zoom === 2 ? -106 : Math.round(116 - ground * zoom),
  };
}
export function wheel(
  e: Pick<WheelEvent, "deltaX" | "deltaY" | "shiftKey" | "deltaMode">,
) {
  const delta =
    Math.abs(e.deltaX) > Math.abs(e.deltaY)
      ? e.deltaX
      : e.shiftKey
        ? e.deltaY
        : 0;
  return delta * (e.deltaMode === 1 ? 16 : e.deltaMode === 2 ? 220 : 1);
}
