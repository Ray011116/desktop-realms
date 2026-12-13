import React, { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { createScene } from "./scene";
import { type View, type Preferences } from "./model";
import "./style.css";

const native = isTauri();
const overlay = native
  ? getCurrentWindow().label === "mountain"
  : location.search === "?mountain";
document.body.className = overlay ? "overlay" : "panel";
const preview: View = {
  prefs: {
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
  revision: 0,
  layout: {
    screens: [],
    height: 166,
    width: 1920,
    activeMonitor: "",
    fullscreen: false,
  },
};
function Landscape({ view }: { view: View }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  const scene = useRef<Awaited<ReturnType<typeof createScene>> | null>(null);
  const latest = useRef(view);
  const [error, setError] = useState("");
  useEffect(() => {
    let active = true;
    createScene(canvas.current!, overlay, latest.current)
      .then((s) => {
        if (!active) {
          s.destroy();
          return;
        }
        scene.current = s;
        s.update(latest.current);
      })
      .catch((e) => setError(String(e)));
    return () => {
      active = false;
      scene.current?.destroy();
    };
  }, []);
  useEffect(() => {
    latest.current = view;
    scene.current?.update(view);
  }, [view]);
  return (
    <>
      <canvas ref={canvas} aria-label="青岚山，弟子行于松林与楼阁之间" />
      {error && <p role="alert">{error}</p>}
    </>
  );
}
function App() {
  const [view, setView] = useState<View | null>(native ? null : preview);
  const [error, setError] = useState("");
  useEffect(() => {
    if (!native) return;
    const sync = (v: View) =>
      setView((last) => (!last || v.revision >= last.revision ? v : last));
    const start = async () => {
      await listen<View>("scene", (event) => sync(event.payload));
      await listen<string>("scene-error", (e) => setError(e.payload));
      sync(await invoke<View>("snapshot"));
    };
    start().catch((e) => setError(String(e)));
  }, []);
  if (!view) return error ? <p role="alert">{error}</p> : null;
  if (overlay) return <Landscape view={view} />;
  const { prefs: p, layout: l } = view;
  const act = (id: string, prefs?: Preferences) => {
    setError("");
    if (native)
      invoke("control", { id, prefs }).catch((e) => setError(String(e)));
    else if (id === "reset") setView(preview);
    else
      setView({
        ...view,
        prefs: prefs ?? p,
        paused: id === "pause" ? !view.paused : view.paused,
        hidden: id === "toggle" ? !view.hidden : view.hidden,
      });
  };
  const save = (patch: Partial<Preferences>) => act("save", { ...p, ...patch });
  const status = view.hidden
    ? "已隐藏"
    : l.fullscreen
      ? "全屏避让"
      : view.paused
        ? "仙山已暂停"
        : "仙山常驻";
  const toggles = [
    ["onTop", "始终置顶", "在其他窗口上方显示仙山"],
    ["hideFullscreen", "全屏时避让", "当前屏幕进入全屏时自动隐藏"],
    ["lowPower", "省电模式", "动画从 24 帧降至 8 帧"],
  ] as const;
  return (
    <main>
      <header>
        <div className="brand">
          <b className="seal">
            青<br />岚
          </b>
          <div>
            <h1>桌上仙山</h1>
            <small>IMMORTAL PEAKS</small>
          </div>
        </div>
        <div className="actions">
          <span
            className={
              "status " +
              (view.hidden || view.paused || l.fullscreen ? "idle" : "")
            }
          >
            {native ? status : "网页预览"}
          </span>
          <button onClick={() => act("pause")}>
            {view.paused ? "继续仙山" : "暂停仙山"}
          </button>
          <button onClick={() => act("toggle")}>
            {view.hidden ? "显示仙山" : "隐藏仙山"}
          </button>
        </div>
      </header>
      <div className="vista">
        <Landscape view={view} />
      </div>
      <div className="settings">
        <section>
          <h2>山景</h2>
          <div className="row">
            <label htmlFor="monitor">显示器</label>
            <select
              id="monitor"
              disabled={!native}
              value={p.monitor}
              onChange={(e) => save({ monitor: e.target.value })}
            >
              <option value="">跟随主屏</option>
              {l.screens.map((s, i) => (
                <option key={s.id} value={s.id}>
                  {i + 1} · {s.width} × {s.height}
                  {s.primary ? " 主屏" : ""}
                </option>
              ))}
              {p.monitor && !l.screens.some((s) => s.id === p.monitor) && (
                <option value={p.monitor}>已断开，暂用主屏</option>
              )}
            </select>
          </div>
          <div className="row">
            <label htmlFor="height">山景高度</label>
            <output>
              {p.height}%　{l.height} px
            </output>
          </div>
          <input
            type="range"
            id="height"
            min="8"
            max="28"
            step="1"
            value={p.height}
            onChange={(e) => save({ height: Number(e.target.value) })}
          />
          <div className="row">
            <span>光景</span>
            <div className="pills">
              {(["auto", "day", "night"] as const).map((v, i) => (
                <button
                  key={v}
                  aria-pressed={p.light === v}
                  title={i ? "" : "按本机时间，早六点至晚六点为晨光"}
                  onClick={() => save({ light: v })}
                >
                  {["随昼夜", "晨光", "月色"][i]}
                </button>
              ))}
            </div>
          </div>
        </section>
        <section>
          <h2>常驻</h2>
          {toggles.map(([id, title, hint]) => (
            <button
              role="switch"
              aria-checked={p[id]}
              key={id}
              onClick={() => save({ [id]: !p[id] })}
            >
              <span>
                {title}
                <small>{hint}</small>
              </span>
              <i />
            </button>
          ))}
        </section>
      </div>
      {view.world && (
        <div className="roster">
          {view.world.state.disciples.map((d, i) => (
            <span key={d.name}>
              <b
                style={{
                  backgroundColor: [
                    "#d95133",
                    "#378d95",
                    "#d89a31",
                    "#9164a9",
                    "#75904d",
                  ][i],
                }}
              />
              {d.name}{" "}
              <small>{d.x === d.target ? d.task : "去" + d.task}</small>
            </span>
          ))}
          <span>成丹 {view.world.state.pills} 枚</span>
        </div>
      )}
      {error && <p role="alert">{error}</p>}
      <footer>
        <span>
          {native
            ? "鼠标可穿透山景，点托盘图标可找回面板。"
            : "仅预览画面，桌面功能请在 Windows 客户端体验。"}
        </span>
        <div className="actions">
          <button className="text" onClick={() => act("reset")}>
            恢复默认
          </button>
          {native && (
            <>
              <button className="text" onClick={() => act("exit")}>
                退出
              </button>
              <button className="primary" onClick={() => act("close")}>
                收起面板
              </button>
            </>
          )}
        </div>
      </footer>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
