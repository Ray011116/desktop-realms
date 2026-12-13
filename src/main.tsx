import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import "./style.css";
import { Landscape, Navigation } from "./Landscape";
import { Journal } from "./Journal";
import { home, locate, type Camera } from "./camera";
import { type View, type Preferences } from "./model";

const native = isTauri();
const overlay = native
  ? getCurrentWindow().label === "mountain"
  : location.search === "?mountain";
document.body.className = overlay ? "overlay" : "panel";
const preview: View = {
  prefs: {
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
function App() {
  const [camera, setCamera] = useState<Camera>(home);
  const [settings, setSettings] = useState(false);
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
  if (overlay)
    return (
      <Landscape overlay view={view} camera={locate(view.prefs.anchor, 1)} />
    );
  const disciples = view.world?.state.disciples ?? [];
  const selected = camera.track === null ? undefined : disciples[camera.track];
  const current = selected ? { ...camera, center: selected.x } : camera;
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
        layout: {
          ...view.layout,
          height: Math.round((1040 * (prefs?.height ?? p.height)) / 100),
        },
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
          <button
            onClick={() => setSettings(!settings)}
            aria-pressed={settings}
          >
            {settings ? "返回观山" : "桌面设置"}
          </button>
          <button onClick={() => act("pause")}>
            {view.paused ? "继续仙山" : "暂停仙山"}
          </button>
          <button onClick={() => act("toggle")}>
            {view.hidden ? "显示仙山" : "隐藏仙山"}
          </button>
        </div>
      </header>
      <div className="vista">
        <Landscape
          view={view}
          camera={current}
          setCamera={(c) => {
            setCamera(c);
            setSettings(false);
          }}
        />
      </div>
      {settings ? (
        <>
          {" "}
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
        </>
      ) : (
        <>
          <Navigation
            camera={current}
            setCamera={setCamera}
            anchor={p.anchor}
            pin={(anchor) => save({ anchor })}
          />
          <div className="observe">
            <div className="observeHead">
              <h2>{selected ? "跟随 · " + selected.name : "青岚山"}</h2>
              <div className="timeControls">
                {selected ? (
                  <button
                    className="text"
                    onClick={() =>
                      setCamera(locate(current.center, current.zoom))
                    }
                  >
                    停止跟随
                  </button>
                ) : (
                  <small>拖动山景或按 ← → 游览，点弟子跟随</small>
                )}
                {native && (
                  <div className="rates" aria-label="世界速度">
                    <small>流速</small>
                    {[1, 5, 10].map((s, i) => (
                      <button
                        key={s}
                        aria-pressed={view.speed === s}
                        onClick={() => act(["normal", "fast", "rapid"][i])}
                      >
                        {s} 倍
                      </button>
                    ))}
                  </div>
                )}
              </div>
            </div>
            <div className="members">
              {disciples.map((d, i) => (
                <button
                  key={i}
                  aria-pressed={camera.track === i}
                  onClick={() =>
                    setCamera({
                      ...current,
                      track: i,
                      zoom: Math.max(2, current.zoom),
                    })
                  }
                >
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
                  {d.name}
                  <small>{d.x === d.target ? d.task : "前往" + d.task}</small>
                </button>
              ))}
            </div>
            {view.world && (
              <Journal
                key={camera.track ?? "all"}
                world={view.world}
                away={view.away}
                person={camera.track}
                visit={(x) => setCamera(locate(x))}
              />
            )}
          </div>
        </>
      )}
      {error && <p role="alert">{error}</p>}
      <footer>
        <span>
          {native
            ? "鼠标可穿透山景，点托盘图标可找回面板。"
            : "仅预览画面，桌面功能请在 Windows 客户端体验。"}
        </span>
        <div className="actions">
          <button
            className="text"
            onClick={() => {
              setCamera(home);
              act("reset");
            }}
          >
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
