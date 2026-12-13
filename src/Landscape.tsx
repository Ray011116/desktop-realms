import React, { useEffect, useRef, useState } from "react";
import { createScene } from "./scene";
import { pan, home, wheel, locate, places, type Camera } from "./camera";
import type { View } from "./model";

export function Landscape({
  view,
  camera,
  setCamera,
  overlay = false,
  onHover,
}: {
  view: View;
  camera: Camera;
  setCamera?: (c: Camera) => void;
  overlay?: boolean;
  onHover?: (i: number | null) => void;
}) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const bubble = useRef<HTMLSpanElement>(null);
  const scene = useRef<Awaited<ReturnType<typeof createScene>> | null>(null);
  const latest = useRef({ view, camera });
  const drag = useRef<{ start: number; center: number; moved: boolean } | null>(
    null,
  );
  const [error, setError] = useState("");
  useEffect(() => {
    let active = true;
    const el = canvas.current!;
    createScene(
      el,
      overlay,
      latest.current.view,
      latest.current.camera,
      bubble.current!,
    )
      .then((s) => {
        if (!active) {
          s.destroy();
          return;
        }
        scene.current = s;
        s.update(latest.current.view, latest.current.camera);
      })
      .catch((e) => setError(String(e)));
    function slide(e: WheelEvent) {
      const dx = wheel(e);
      if (!dx || !setCamera) return;
      e.preventDefault();
      const c = latest.current.camera;
      const next = pan(c.center, c.zoom, dx, el.width / el.clientWidth);
      latest.current.camera = next;
      setCamera(next);
    }
    el.addEventListener("wheel", slide, { passive: false });
    return () => {
      active = false;
      el.removeEventListener("wheel", slide);
      scene.current?.destroy();
    };
  }, []);
  useEffect(() => {
    latest.current = { view, camera };
    scene.current?.update(view, camera);
  }, [view, camera.center, camera.zoom, camera.track]);
  return (
    <>
      <canvas
        data-region={view.region}
        data-events={view.world?.state.events.length}
        ref={canvas}
        aria-label={
          overlay
            ? view.fantasy
              ? "咫尺奇境"
              : "方寸仙土"
            : "拖动游览，点人物跟随，左右键平移，Home 回到全景"
        }
        tabIndex={overlay ? -1 : 0}
        onKeyDown={(e) => {
          if (!setCamera) return;
          if (e.key === "Home") setCamera(home);
          else if (e.key === "ArrowLeft" || e.key === "ArrowRight")
            setCamera(
              pan(
                camera.center,
                camera.zoom,
                e.key === "ArrowLeft" ? -72 : 72,
                1,
              ),
            );
          else return;
          e.preventDefault();
        }}
        onPointerDown={(e) => {
          if (!setCamera || e.button !== 0 || !e.isPrimary) return;
          e.currentTarget.setPointerCapture(e.pointerId);
          drag.current = {
            start: e.clientX,
            center: camera.center,
            moved: false,
          };
        }}
        onPointerMove={(e) => {
          const d = drag.current;
          if (!d && onHover) {
            const el = e.currentTarget,
              r = el.getBoundingClientRect();
            const i =
              scene.current?.hit(
                ((e.clientX - r.left) * el.width) / r.width,
                ((e.clientY - r.top) * el.height) / r.height,
              ) ?? -1;
            onHover(i < 0 ? null : i);
          }
          if (!setCamera || !d || !e.isPrimary) return;
          const dx = d.start - e.clientX;
          if (Math.abs(dx) > 3 || d.moved) {
            d.moved = true;
            setCamera(
              pan(
                d.center,
                camera.zoom,
                dx,
                e.currentTarget.width / e.currentTarget.clientWidth,
              ),
            );
          }
        }}
        onPointerLeave={() => onHover?.(null)}
        onPointerCancel={() => {
          drag.current = null;
        }}
        onPointerUp={(e) => {
          if (!drag.current || !setCamera || !e.isPrimary) return;
          const d = drag.current;
          drag.current = null;
          if (d.moved) return;
          const el = e.currentTarget,
            r = el.getBoundingClientRect();
          const i =
            scene.current?.hit(
              ((e.clientX - r.left) * el.width) / r.width,
              ((e.clientY - r.top) * el.height) / r.height,
            ) ?? -1;
          if (i >= 0 && view.world)
            setCamera({ ...camera, zoom: Math.max(2, camera.zoom), track: i });
        }}
      />
      <span ref={bubble} className="whisper" hidden />
      {error && <p role="alert">{error}</p>}
    </>
  );
}

export function Navigation({
  camera,
  setCamera,
  pin,
  anchor,
  sites = places,
}: {
  camera: Camera;
  setCamera: (c: Camera) => void;
  pin: (x: number) => void;
  anchor: number;
  sites?: typeof places;
}) {
  const here = anchor === camera.center;
  return (
    <nav className="navigation" aria-label="游览当前世界">
      <div className="places">
        <button onClick={() => setCamera(home)}>全景</button>
        {[...sites]
          .sort((a, b) => a.x - b.x)
          .map((p) => (
            <button
              key={p.x}
              aria-pressed={camera.track === null && camera.center === p.x}
              onClick={() => setCamera(locate(p.x))}
            >
              {p.name}
            </button>
          ))}
      </div>
      <div className="lens">
        {[1, 2, 3].map((z) => (
          <button
            key={z}
            aria-label={"放大 " + z + " 倍"}
            aria-pressed={camera.zoom === z}
            onClick={() => setCamera({ ...camera, zoom: z })}
          >
            {z}×
          </button>
        ))}
        <button
          className="pin"
          title="固定桌面中心，跟随只影响面板"
          disabled={here}
          onClick={() => pin(camera.center)}
        >
          {here ? "桌面定景" : "定在桌面"}
        </button>
      </div>
    </nav>
  );
}
