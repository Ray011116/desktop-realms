import React, { useState, useEffect } from "react";
import { rank, type View, type Command } from "./model";
import { Landscape } from "./Landscape";
import { home, locate, type Camera } from "./camera";
import "./territory.css";

type Props = { v: View; command: Command };
export function Roles({ v, command }: Props) {
  return (
    <div className="tools roles" role="group" aria-label="切换身份">
      <b>身份</b>
      {["观察", "掌门", "天道"].map((role) => (
        <button
          key={role}
          onClick={() => command(role)}
          aria-pressed={role === v.role}
        >
          {role}
        </button>
      ))}
    </div>
  );
}

export function Orders({ v, command }: Props) {
  const land = v.world!.state.land!;
  if (v.role === "观察") return null;
  return (
    <div className="tools orders">
      <b>
        {land.name} · {v.role === "掌门" ? land.policy : "天道"}
      </b>
      {v.role === "掌门" &&
        ((v.region ?? 0) < 2 ? (
          <>
            {["放养", "传功", "护田"].map((p) => (
              <button
                key={p}
                onClick={() => command(p)}
                aria-pressed={land.policy === p}
              >
                {p}
              </button>
            ))}
            <button
              title="花费三枚护脉丹，扩建等级最低的一处设施"
              onClick={() => command("扩建")}
            >
              扩建 · 3 丹
            </button>
            <button onClick={() => command("招徒")}>招徒 · 2 丹</button>
          </>
        ) : (
          <span>仅本宗和分峰可下令</span>
        ))}
      {v.role === "天道" && (
        <>
          <button onClick={() => command("降雨")}>降雨</button>
          <button
            title="提升本地悟性最低的一名门人"
            onClick={() => command("点化")}
          >
            点化
          </button>
          <button onClick={() => command("造物")}>赐丹</button>
          <button
            title="根据地势和当前资源增添设施"
            onClick={() => command("造境")}
          >
            造境
          </button>
        </>
      )}
    </div>
  );
}

export function Atlas({ v, command }: Props) {
  const [seed, setSeed] = useState(() =>
    String(crypto.getRandomValues(new Uint32Array(1))[0]),
  );
  const land = v.world!.state.land!;
  const n = Number(seed);
  return (
    <div className="atlas">
      <div className="strip">
        <h2>方寸仙土</h2>
        <small>第 {1 + Math.floor(v.world!.tick / 240)} 年 · 每年 240 步</small>
        <select
          aria-label="存档"
          value={v.seed}
          onChange={(e) => command("switch", Number(e.target.value))}
        >
          {v.slots?.map((s) => (
            <option key={s} value={s}>
              种子 {s}
            </option>
          ))}
        </select>
        <input
          aria-label="新世界种子"
          title="相同种子可重现同一开局"
          inputMode="numeric"
          value={seed}
          onChange={(e) =>
            setSeed(e.target.value.replace(/\D/g, "").slice(0, 10))
          }
        />
        <button
          title="随机种子"
          onClick={() =>
            setSeed(String(crypto.getRandomValues(new Uint32Array(1))[0]))
          }
        >
          换种
        </button>
        <button
          disabled={!seed || n > 4294967295 || v.slots?.includes(n)}
          onClick={() => command("create", n)}
        >
          另开一界
        </button>
      </div>
      <div className="lands">
        {v.map?.map((a, i) => (
          <button
            key={i}
            aria-pressed={i === v.region}
            onClick={() => command("visit", i)}
          >
            <small>{a.kind}</small>
            <strong>{a.name}</strong>
            <small>
              声望 {a.renown} · 交情 {a.ties}
            </small>
          </button>
        ))}
      </div>
      <small>
        {v.role === "观察"
          ? "仅观察，不改变进程。角色选择在桌面和面板间同步。"
          : v.role === "掌门"
            ? "护田优先汲水，传功加快高阶研修，扩建缩短作业。"
            : "降雨补足田水，点化提升悟性，赐丹增加三枚护脉丹，造境按当地需求增添设施。"}
      </small>
      <div className="buildings">
        {land.sites.map((s) => (
          <span
            key={s.kind}
            title={s.built ? "第 " + s.built + " 步建成或扩建" : "开山旧址"}
          >
            {s.name} · {s.tier}阶
          </span>
        ))}
      </div>
      <div className="road">
        {v.trips?.map((j) => (
          <button
            key={j.depart}
            onClick={() => command("visit", j.destination)}
          >
            {j.name} · {v.map![j.source].name} → {v.map![j.destination].name} ·{" "}
            {j.arrived ? "已抵达" : "在路上"} · {j.back - v.world!.tick}{" "}
            步后归来
          </button>
        ))}
      </div>
      <div className="ledger">
        {v.notices?.slice(0, 30).map((e, i) => (
          <button key={i} onClick={() => command("visit", e.region)}>
            <small>
              第 {e.tick} 步 · {v.map![e.region].name}
            </small>
            {e.text}
          </button>
        ))}
        {!v.notices?.length && <small>等候第一位远行的门人。</small>}
      </div>
    </div>
  );
}

export function Legacy({
  v,
  command,
  follow,
}: {
  v: View;
  command: Command;
  follow: (i: number) => void;
}) {
  const state = v.world!.state;
  return (
    <div className="atlas">
      <div className="strip">
        <h2>{state.land?.name} · 门谱</h2>
        <small>点名字跟随门人</small>
      </div>
      <div className="ledger legacy">
        {state.disciples.map((d, i) => (
          <button key={i} onClick={() => follow(i)}>
            <strong>
              {d.name} · {d.life?.age} 岁
            </strong>
            <span>
              {rank(d)} · {d.life?.nature} ·{" "}
              {["药师", "司水", "修行", "丹师", "修行"][d.life?.duty ?? 4]} ·
              悟性 {d.life?.talent}　师承 {d.life?.master || "开山一代"}　
              {d.life?.method || "尚未成法"}　{d.life?.relic}
            </span>
          </button>
        ))}
      </div>
      <div className="strip">
        <h2>前人遗泽</h2>
        <small>寿尽时留下手札和传法记录</small>
      </div>
      <div className="ledger legacy">
        {state.retired?.map((a) => (
          <div key={a.uid}>
            <b>
              {a.name} · 享年 {a.age}
            </b>
            　第 {a.tick} 步辞世。{a.master && "师从" + a.master + "。"}
            {a.relic} {a.method} 传给 {a.heir}。
          </div>
        ))}
        {!state.retired?.length && <small>山中尚无故人。</small>}
      </div>
      <div className="strip">
        {v.map?.map((l, i) => (
          <button
            key={i}
            aria-pressed={i === v.region}
            onClick={() => command("visit", i)}
          >
            {l.name}
          </button>
        ))}
      </div>
    </div>
  );
}

export function Floating({
  v,
  command,
  act,
  error,
}: Props & { act: (id: string) => void; error: string }) {
  const [camera, setCamera] = useState<Camera>(() => locate(v.prefs.anchor, 1));
  const [hover, setHover] = useState<number | null>(null);
  const [tools, setTools] = useState(false);
  const [page, setPage] = useState(0);
  useEffect(() => {
    setCamera(locate(v.prefs.anchor, 1));
    setHover(null);
    setPage(0);
  }, [v.seed, v.region, v.prefs.anchor]);
  useEffect(() => {
    if (!v.interactive) {
      setHover(null);
      setTools(false);
    }
  }, [v.interactive]);
  const world = v.world;
  const ds = world?.state.disciples ?? [];
  const target = camera.track === null ? undefined : ds[camera.track];
  const current = target ? { ...camera, center: target.x } : camera;
  const chosen = hover ?? camera.track;
  const d = chosen === null ? undefined : ds[chosen];
  const land = world?.state.land;
  const entries =
    d && world
      ? [...world.state.events, ...world.state.milestones]
          .filter((e) => e.who === chosen && e.uid === d.life?.uid)
          .sort((a, b) => b.tick - a.tick)
      : [];
  const record = entries[page % entries.length];
  const jump = (c: Camera) => {
    setCamera(c);
    setPage(0);
    setHover(null);
    setTools(false);
  };
  const enabled = !!v.interactive;
  return (
    <div className={"floating " + (enabled ? "active" : "")}>
      {enabled && (
        <div className="dock">
          <div className="rail">
            <b>方寸仙土</b>
            <button
              title="上一处"
              onClick={() =>
                command(
                  "visit",
                  ((v.region ?? 0) + v.map!.length - 1) % v.map!.length,
                )
              }
            >
              ‹
            </button>
            <strong>{land?.name}</strong>
            <button
              title="下一处"
              onClick={() =>
                command("visit", ((v.region ?? 0) + 1) % v.map!.length)
              }
            >
              ›
            </button>
            <button onClick={() => jump(home)}>全景</button>
            {land?.sites.map((s) => (
              <button key={s.kind} onClick={() => jump(locate(s.x))}>
                {s.name}
              </button>
            ))}
            <button
              onClick={() => jump({ ...current, zoom: (current.zoom % 3) + 1 })}
            >
              {camera.zoom}×
            </button>
            <button aria-pressed={tools} onClick={() => setTools(!tools)}>
              身份 · {v.role} / 操作
            </button>
            <button onClick={() => act("pause")}>
              {v.paused ? "继续" : "暂停"}
            </button>
            <button onClick={() => act("show")}>面板</button>
            <button className="pass" onClick={() => act("interact")}>
              恢复穿透 {v.shortcut}
            </button>
          </div>
          <div className="rail">
            {error ? (
              <span role="alert">{error}</span>
            ) : tools ? (
              <>
                <Roles v={v} command={command} />
                <Orders v={v} command={command} />
                <small>{v.notices?.[0]?.text || "切换身份后可在此操作"}</small>
              </>
            ) : (
              <>
                {ds.map((a, i) => (
                  <button
                    key={i}
                    aria-pressed={camera.track === i}
                    onClick={() =>
                      jump({
                        ...current,
                        track: i,
                        zoom: Math.max(2, current.zoom),
                      })
                    }
                  >
                    {a.name}
                  </button>
                ))}
                {d ? (
                  <>
                    <strong>
                      {d.name} · {rank(d)} · {d.life?.away ? "历练" : d.task}
                    </strong>
                    <span>{record ? record.text : d.reason || "暂无记录"}</span>
                    {entries.length > 1 && (
                      <button
                        onClick={() => setPage((page + 1) % entries.length)}
                      >
                        下一条
                      </button>
                    )}
                    {camera.track !== null && (
                      <button
                        onClick={() =>
                          jump(locate(current.center, current.zoom))
                        }
                      >
                        取消跟随
                      </button>
                    )}
                  </>
                ) : (
                  <small>
                    拖动游览 · 悬停看近况 · 点击跟随　
                    {v.trips?.[0]?.name && v.trips[0].name + " 外出中"}
                  </small>
                )}
              </>
            )}
          </div>
        </div>
      )}
      <div className="ridge">
        {land && (
          <div className="plaque" aria-label="桌面当前区域">
            <span>{land.kind}</span>
            {land.name}
          </div>
        )}
        <Landscape
          overlay
          view={v}
          camera={current}
          setCamera={jump}
          onHover={enabled ? setHover : undefined}
        />
      </div>
    </div>
  );
}
