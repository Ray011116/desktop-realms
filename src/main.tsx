import pkg from "../package.json";
import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./style.css";
import { Landscape, Navigation } from "./Landscape";
import { Journal } from "./Journal";
import { Stories } from "./Stories";
import { Guide } from "./Guide";
import { Atlas, Floating, Legacy, Roles, Orders } from "./Territory";
import { robes, landmarks, type Command } from "./model";
import { home, locate, type Camera } from "./camera";
import { type View, type Preferences } from "./model";

const native = isTauri();
const overlay = native
  ? getCurrentWindow().label === "mountain"
  : location.search === "?mountain";
document.body.className = overlay ? "overlay" : "panel";
const preview: View = {
  prefs: {
    highlights: true,
    bubbles: true,
    weather: true,
    wonders: true,
    tour: true,
    dwell: 12,
    broadcast: true,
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
  const [tab, setTab] = useState("观山");
  const [pending, setPending] = useState<{
    area: number;
    uid: number;
    seed?: number;
  } | null>(null);
  const [settings, setSettings] = useState(false);
  const [view, setView] = useState<View | null>(native ? null : preview);
  const [error, setError] = useState("");
  useEffect(() => {
    if (!native) return;
    const sync = (v: View) =>
      setView((last) => (!last || v.revision > last.revision ? v : last));
    const start = async () => {
      // Global listeners also receive the other window's projection, which
      // may show another land and omit its journal in click-through mode.
      const local = getCurrentWindow();
      await local.listen<View>("scene", (event) => sync(event.payload));
      await local.listen<string>("scene-error", (e) => setError(e.payload));
      sync(await invoke<View>("fetch"));
    };
    start().catch((e) => setError(String(e)));
  }, []);
  useEffect(() => {
    setCamera(home);
  }, [view?.seed, view?.region, view?.world?.state.land?.era]);
  useEffect(() => {
    setCamera(home);
    setPending(null);
    setSettings(false);
    setTab("观山");
  }, [view?.fantasy]);
  const focusedUid =
    camera.track === null
      ? null
      : view?.world?.state.disciples[camera.track]?.life?.uid;
  const tracked = React.useRef<number | null | undefined>(null);
  useEffect(() => {
    tracked.current = null;
  }, [view?.seed, view?.region]);
  useEffect(() => {
    if (
      tracked.current != null &&
      focusedUid !== tracked.current &&
      camera.track === trackedIndex.current
    )
      setCamera(home);
    tracked.current = focusedUid;
    trackedIndex.current = camera.track;
  }, [focusedUid, camera.track]);
  const trackedIndex = React.useRef<number | null>(null);
  useEffect(() => {
    if (!pending || !view) return;
    if (view.seed !== pending.seed) {
      setPending(null);
      return;
    }
    if (view.region !== pending.area) return;
    const index =
      view.world?.state.disciples.findIndex(
        (d) => d.life?.uid === pending.uid,
      ) ?? -1;
    if (index >= 0) {
      setTab("观山");
      setCamera({ ...home, track: index, zoom: 2 });
    } else setError("该人物已经离开。");
    setPending(null);
  }, [pending, view?.region, view?.seed]);
  useEffect(() => {
    if (error) {
      const h = setTimeout(() => setError(""), 5000);
      return () => clearTimeout(h);
    }
  }, [error]);
  if (!view) return error ? <p role="alert">{error}</p> : null;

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
  const command: Command = (command, value = view.region ?? 0, target) => {
    setError("");
    invoke("realm", {
      command,
      value,
      target,
      seed: view.seed,
      fantasy: !!view.fantasy,
      era: view.world?.state.land?.era,
    }).catch((e) => setError(String(e)));
  };
  if (overlay)
    return (
      <Floating
        key={String(view.fantasy)}
        v={view}
        act={act}
        command={command}
        error={error}
      />
    );
  const land = view.world?.state.land;
  const star = !!view.fantasy;
  const save = (patch: Partial<Preferences>) => act("save", { ...p, ...patch });
  const status = view.hidden
    ? "已隐藏"
    : l.fullscreen
      ? "全屏避让"
      : view.paused
        ? "世界已暂停"
        : "桌面常驻";
  const toggles = [
    ["tour", "自动巡游", "全景、两处地标、下一地区。手动移动或定景会关闭巡游"],
    ["highlights", "大事运镜", "巡游时遇到大事，切到现场 9 秒后返回"],
    ["broadcast", "事件播报", "穿透时显示各地近况，优先播报牵挂的人物"],
    ["onTop", "始终置顶", "在其他窗口上方显示桌景"],
    ["hideFullscreen", "全屏时避让", "当前屏幕进入全屏时自动隐藏"],
    ["lowPower", "省电模式", "穿透时 8 帧降至 3 帧，交互时 24 帧降至 8 帧"],
  ] as const;
  return (
    <main className={star ? "stars" : ""} key={String(star)}>
      <header>
        <div className="brand">
          <b className="seal">
            {land?.name[0] ?? "方"}
            <br />
            {land?.name[1] ?? "寸"}
          </b>
          <div>
            <h1>桌上仙山</h1>
            <small>
              {star ? "星桥纪行" : "方寸仙土"} · {land?.name ?? "观山"}　v
              {pkg.version}
            </small>
          </div>
        </div>
        {native && (
          <div role="group" className="worlds" aria-label="世界观">
            {["方寸仙土", "星桥纪行"].map((name, i) => (
              <button
                key={name}
                aria-pressed={i === Number(star)}
                onClick={() => command("theme", i)}
                title="保存当前世界，接续另一世界的最后一档"
              >
                {name}
              </button>
            ))}
          </div>
        )}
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
            {settings ? (star ? "返回观旅" : "返回观山") : "桌面设置"}
          </button>
          <button onClick={() => act("pause")}>
            {star
              ? view.paused
                ? "继续世界"
                : "暂停世界"
              : view.paused
                ? "继续仙山"
                : "暂停仙山"}
          </button>
          <button onClick={() => act("toggle")}>
            {star
              ? view.hidden
                ? "显示桌景"
                : "隐藏桌景"
              : view.hidden
                ? "显示仙山"
                : "隐藏仙山"}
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
            setTab("观山");
          }}
        />
      </div>
      {land && (
        <div className="zonebar">
          <div className="mini">
            {["观山", "山河", "门谱", "牵挂"].map((t, i) => (
              <button
                key={t}
                aria-pressed={!settings && tab === t}
                onClick={() => {
                  setSettings(false);
                  setTab(t);
                }}
              >
                {star ? ["观旅", "大陆", "公会", "牵挂"][i] : t}
              </button>
            ))}
            <select
              aria-label="切换区域"
              value={view.region}
              onChange={(e) => command("visit", Number(e.target.value))}
            >
              {view.map?.map((a, i) => (
                <option key={i} value={i}>
                  {a.kind} · {a.name}
                </option>
              ))}
            </select>
          </div>
          <div className="mini">
            <small>{view.shortcut || "快捷键已占用，使用托盘切换"}</small>
            <button
              aria-pressed={view.interactive}
              onClick={() => act("interact")}
            >
              {view.interactive ? "恢复穿透" : "桌面交互"}
            </button>
          </div>
        </div>
      )}
      {land && !settings && (
        <div className="identity">
          <Roles v={view} command={command} />
          {view.role === "观察" ? (
            <small>
              {star
                ? "本月委托 · " + view.quest
                : "在宗门或分峰点掌门任职 · 天道可指定赐丹对象"}
            </small>
          ) : (
            <Orders
              key={[view.seed, view.region, land.era].join("-")}
              v={view}
              command={command}
            />
          )}
        </div>
      )}
      {settings ? (
        <>
          {" "}
          <div className="settings">
            <section>
              <h2>桌景</h2>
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
              {(
                [
                  [
                    "weather",
                    "时令天气",
                    "随地区与节气变化，天道降雨时优先显示雨景",
                  ],
                  ["bubbles", "人物气泡", "偶尔显示人物此刻的想法和打算"],
                  [
                    "wonders",
                    "稀有景象",
                    "留意天空中的流星、仙鹤、云舟和星翼龙",
                  ],
                ] as const
              ).map(([id, title, hint]) => (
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
            <section>
              <h2>常驻</h2>
              <div className="row">
                <span>镜头停留</span>
                <div className="pills">
                  {[6, 12, 24].map((seconds) => (
                    <button
                      key={seconds}
                      aria-pressed={p.dwell === seconds}
                      onClick={() => save({ dwell: seconds })}
                    >
                      {seconds} 秒
                    </button>
                  ))}
                </div>
              </div>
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
      ) : tab === "牵挂" ? (
        <Stories
          v={view}
          command={command}
          follow={(area, uid) => {
            setPending({ area, uid, seed: view.seed });
            if (area !== view.region) command("visit", area);
          }}
        />
      ) : tab === "山河" ? (
        <Atlas key={view.seed} v={view} command={command} />
      ) : tab === "门谱" ? (
        <Legacy
          v={view}
          command={command}
          follow={(i) => {
            setCamera({ ...home, track: i, zoom: 2 });
            setTab("观山");
          }}
        />
      ) : (
        <>
          <Navigation
            sites={landmarks(land)}
            camera={current}
            setCamera={setCamera}
            anchor={!p.tour && view.region === view.desktopArea ? p.anchor : -1}
            pin={(anchor) => command("pin", anchor)}
          />
          {land && <Guide view={view} />}
          <div className="observe">
            <div className="observeHead">
              <h2>
                {selected
                  ? "跟随 · " + selected.name
                  : (land?.name ?? "青岚山")}
              </h2>
              <div className="timeControls">
                {selected?.life && (
                  <button
                    aria-pressed={view.watching?.includes(selected.life.uid)}
                    onClick={() =>
                      command("watch", view.region, selected.life!.uid)
                    }
                  >
                    {view.watching?.includes(selected.life.uid)
                      ? "已关注"
                      : "关注"}
                  </button>
                )}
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
                  <small>拖动山景或按 ← → 游览，点人物跟随</small>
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
                      backgroundColor:
                        robes[(d.life?.appearance ?? i) % robes.length],
                    }}
                  />
                  {d.name}
                  <small>
                    {d.life?.away
                      ? "外出历练"
                      : d.x === d.target
                        ? d.task
                        : star
                          ? d.task
                          : "前往" + d.task}
                  </small>
                </button>
              ))}
            </div>
            {view.world && (
              <Journal
                key={[view.seed, view.region, camera.track ?? "all"].join("-")}
                world={view.world}
                ranks={view.ranks}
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
            ? "托盘可切换交互。收起后只推进当前世界。"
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
