import { Library } from "./Library";
import { weather } from "./atmosphere";
import React, { useState, useEffect } from "react";
import { rank, type View, type Command, landmarks, dormant } from "./model";
import { Landscape } from "./Landscape";
import { home, locate, type Camera } from "./camera";
import "./territory.css";
import { Roster } from "./Roster";
import { season } from "./Guide";

type Props = { v: View; command: Command };
export function Roles({ v, command }: Props) {
  return (
    <div className="tools roles" role="group" aria-label="切换身份">
      <b>身份</b>
      {(v.fantasy ? ["观察", "会长", "造物主"] : ["观察", "掌门", "天道"]).map(
        (role) => (
          <button
            key={role}
            onClick={() => command(role)}
            aria-pressed={role === v.role}
          >
            {role}
          </button>
        ),
      )}
    </div>
  );
}

export function Orders({
  v,
  command,
  desktop = false,
}: Props & { desktop?: boolean }) {
  const land = v.world!.state.land!;
  const [uid, setUid] = useState(0);
  const ds = v.world!.state.disciples;
  const person = ds.find((d) => d.life?.uid === uid);
  const owner = land.owner == null ? null : v.map?.[land.owner];
  const school = v.school == null ? null : v.map?.[v.school];
  if (v.role === "观察") return null;
  if (v.fantasy) {
    const g = v.world!.state.guild!;
    return (
      <div className="tools orders">
        {v.role === "会长" ? (
          <>
            <b>执掌 {school?.name}</b>
            {v.region !== v.school ? (
              <button onClick={() => command("会长")}>
                改任{land.name}会长
              </button>
            ) : (
              <>
                <small>
                  {g.gold} 金 · 兽患 {g.danger}
                </small>
                {["均衡", "休养", "育新", "远征"].map((p) => (
                  <button
                    key={p}
                    aria-pressed={land.policy === p}
                    onClick={() => command(p)}
                  >
                    {p}
                  </button>
                ))}
                <button onClick={() => command("巡防")}>巡防 · 6 金</button>
                <button onClick={() => command("扩建")}>扩建 · 18 金</button>
              </>
            )}
          </>
        ) : (
          <>
            <b>{land.name}</b>
            <button onClick={() => command("赐金")}>赐金 ×15</button>
            <button
              disabled={g.omen}
              title="下月安排古龙或新航路委托"
              onClick={() => command("星谕")}
            >
              {g.omen ? "星谕已下" : "星谕"}
            </button>
            {desktop ? (
              <button
                onClick={() =>
                  setUid(ds[(ds.indexOf(person!) + 1) % ds.length].life!.uid)
                }
              >
                {person?.name || "选择旅人"} ⇄
              </button>
            ) : (
              <select
                aria-label="赐福对象"
                value={person ? uid : 0}
                onChange={(e) => setUid(Number(e.target.value))}
              >
                <option value={0}>选择旅人</option>
                {ds.map((d) => (
                  <option key={d.life!.uid} value={d.life!.uid}>
                    {d.name}
                  </option>
                ))}
              </select>
            )}
            <button
              disabled={!person}
              title="增加六点经验并消除疲劳"
              onClick={() => command("赐福", v.region, uid)}
            >
              赐福
            </button>
          </>
        )}
      </div>
    );
  }
  if (dormant(land)) return <small>{land.name}尚无聚落，暂时无法下令。</small>;
  return (
    <div className="tools orders">
      <b>
        {v.role === "掌门" ? "执掌 " + school?.name : land.name + " · 天道"}
      </b>
      {v.role === "掌门" &&
        (school && land.owner === v.school ? (
          <>
            <small>
              {land.name} · 公库 {v.world!.state.pills} 丹
            </small>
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
        ) : owner ? (
          <button onClick={() => command("掌门")}>改任{owner.name}掌门</button>
        ) : (
          <span>此地不属本门</span>
        ))}
      {v.role === "天道" && (
        <>
          {desktop ? (
            <button
              title="轮换赐丹和点化对象"
              onClick={() => {
                const options = [0, ...ds.map((a) => a.life!.uid)];
                setUid(options[(options.indexOf(uid) + 1) % options.length]);
              }}
            >
              {uid ? (person?.name ?? "已离开") : "公库"} ·{" "}
              {uid ? person?.life?.pouch : v.world!.state.pills} 丹 ⇄
            </button>
          ) : (
            <select
              aria-label="赐丹和点化对象"
              value={uid}
              onChange={(e) => setUid(Number(e.target.value))}
            >
              <option value={0}>公库 · {v.world!.state.pills} 丹</option>
              {uid !== 0 && !person && <option value={uid}>此人已离开</option>}
              {ds.map((d) => (
                <option key={d.life?.uid} value={d.life?.uid}>
                  {d.name} · {d.life?.pouch} 丹
                </option>
              ))}
            </select>
          )}
          <button
            disabled={uid !== 0 && !person}
            onClick={() => command("造物", v.region, uid || undefined)}
          >
            赐丹 ×3
          </button>
          <button
            disabled={uid !== 0 && !person}
            onClick={() => command("点化", v.region, uid || undefined)}
          >
            {uid ? "点化此人" : "点化悟性最低者"}
          </button>
          <button onClick={() => command("降雨")}>降雨</button>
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
  const market = v.world!.state.market;
  const council = v.world!.state.banner;
  const land = v.world!.state.land!;
  const [mode, setMode] = useState(false);
  const [years, setYears] = useState(0);
  const [restore, setRestore] = useState(0);
  const owner = land.owner == null ? null : v.map?.[land.owner];
  const log = mode ? v.history : v.notices;
  return (
    <div className="atlas">
      <Library v={v} command={command} />
      <details className="manual points">
        <summary>留档与恢复 · {v.points?.length ?? 0} 份</summary>
        <div className="strip">
          <button onClick={() => command("keep")}>手动留档</button>
          <small>
            手动、推演前、恢复前各保留最近四份。恢复整个世界后暂停。
          </small>
        </div>
        {v.points?.map((p) => (
          <div className="strip" key={p.id}>
            <span>
              第 {1 + Math.floor(p.tick / 240)} 年 · 第 {p.tick} 步　{p.label} ·
              #{p.id}
            </span>
            {restore === p.id ? (
              <div className="tools">
                <button
                  onClick={() => {
                    command("restore", p.id);
                    setRestore(0);
                    setYears(0);
                  }}
                >
                  保留当前并恢复
                </button>
                <button onClick={() => setRestore(0)}>取消</button>
              </div>
            ) : (
              <button
                onClick={() => {
                  setRestore(p.id);
                  setYears(0);
                }}
              >
                恢复此档
              </button>
            )}
          </div>
        ))}
      </details>
      <div className="lands">
        {v.map?.map((a, i) => (
          <button
            key={i}
            aria-pressed={i === v.region}
            onClick={() => command("visit", i)}
          >
            <small>
              {a.kind} · {a.population} 人
            </small>
            <strong>{a.name}</strong>
            <small>
              声望 {a.renown} · 交情 {a.ties}
            </small>
          </button>
        ))}
      </div>
      <div className="strip timeskip">
        <b>
          {land.name} ·{" "}
          {owner && land.owner !== v.region ? "属 " + owner.name : land.kind} ·{" "}
          {land.population} 人
        </b>
        {years === 0 ? (
          <div className="tools">
            {[10, 100].map((y) => (
              <button key={y} onClick={() => setYears(y)}>
                推演 {y} 年
              </button>
            ))}
          </div>
        ) : (
          <div className="tools">
            <small>全世界将推进并立即保存，人物可能离世。</small>
            <button
              onClick={() => {
                command("years", years);
                setYears(0);
                setMode(true);
              }}
            >
              确认 {years} 年
            </button>
            <button onClick={() => setYears(0)}>取消</button>
          </div>
        )}
      </div>
      <small>
        {land.former.length > 0 ? "旧称 " + land.former.join(" → ") + "　" : ""}
        {land.lean > 0 ? "人口凋零，山门有离散之险。" : ""}
        {dormant(land)
          ? "地界尚在演化。"
          : `关键人物 ${v.world!.state.disciples.length} 人，其他人口按年结算。方针 · ${land.policy}`}
      </small>
      {!dormant(land) && (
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
      )}
      {!dormant(land) && (
        <details className="manual">
          <summary>
            邦交 · {v.accords?.length ?? 0} 处往来　
            {v.fantasy
              ? "互市 · 盟援 · 航路争端"
              : ((
                  {
                    世家: "商队入丹",
                    王朝: "开仓修渠",
                    妖族: "灵兽采药",
                    分峰: "融雪回泉",
                  } as Record<string, string>
                )[land.kind] ?? "山门讲道")}{" "}
            {v.fantasy ? "" : "· 每五年一次"}
          </summary>
          <div className="ledger">
            {v.accords?.length ? (
              [...v.accords]
                .sort((a, b) => b.tick - a.tick)
                .map((e) => {
                  const id = e.a === v.region ? e.b : e.a;
                  return (
                    <button key={id} onClick={() => command("visit", id)}>
                      <strong>
                        {v.map![id].name} · {e.label} {e.score}
                      </strong>
                      第 {1 + Math.floor(e.tick / 240)} 年 · {e.news}
                    </button>
                  );
                })
            ) : (
              <small>还没有往来。盟友优先救援，交恶时停止互助。</small>
            )}
          </div>
        </details>
      )}
      {council && !dormant(land) && (
        <details className="manual councils">
          <summary>
            {v.fantasy ? "商路同盟" : "山河盟"} ·{" "}
            {council.leader != null
              ? "盟主 " + v.map?.[council.leader]?.name
              : v.leagues?.some(([j]) => j === v.region)
                ? "本地领盟"
                : "独立"}
            　影响力 {council.power}　
            {council.tension ? "离心 " + council.tension + "/3" : ""}
          </summary>
          <p>
            {council.last ||
              "每年评议一次，人口、声望、商贸和危机决定各地的影响力。"}
          </p>
          <small>
            盟内互济和会费走市库。缺货、争端或成员势力反超会积累离心。地方身份和指令权限独立。
          </small>
          <div className="leagueList">
            {v.leagues?.map(([head, power], i) =>
              dormant(v.map?.[i]) ? null : (
                <button
                  key={i}
                  onClick={() => command("visit", i)}
                  aria-pressed={i === v.region}
                >
                  <strong>
                    {v.map?.[i].name} · {power}
                  </strong>
                  <br />
                  {head != null
                    ? "归盟 " + v.map?.[head].name
                    : v.leagues?.some(([id]) => id === i)
                      ? "领盟"
                      : "独立"}
                </button>
              ),
            )}
          </div>
        </details>
      )}
      {market && !dormant(land) && (
        <details className="manual market">
          <summary>
            市集 · 市库 {market.treasury} 钱 · 商队往来 {market.deliveries} 次　
            {market.shortage ? "缺货 " + market.shortage + " 季" : "供给充足"}
          </summary>
          <div className="strip">
            {(v.fantasy ? ["干粮", "晶石"] : ["药种", "玉砂"]).map(
              (name, i) => (
                <b key={name}>
                  {name} {market.specialty === i ? "· 特产" : ""}　库存{" "}
                  {market.stock[i]}　市价 {market.price[i]} 钱
                </b>
              ),
            )}
          </div>
          <small>
            每季产销。盟友享折扣，交恶会断商。年末供给充足时，市库有余可补贴
            {v.fantasy ? "公会" : "药庐"}。
          </small>
          {market.log.map(([at, line], i) => (
            <p key={i}>
              第 {Math.floor(at / 240) + 1} 年 ·{" "}
              {["春", "夏", "秋", "冬"][Math.floor(at / 60) % 4]}　{line}
            </p>
          ))}
        </details>
      )}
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
      <div className="tools">
        <button onClick={() => setMode(false)} aria-pressed={!mode}>
          往来近况
        </button>
        <button onClick={() => setMode(true)} aria-pressed={mode}>
          {v.fantasy ? "大陆志 · 职业与盟约" : "山河志 · 兴衰沿革"}
        </button>
      </div>
      <div className="ledger">
        {log?.slice(0, mode ? 100 : 30).map((e, i) => (
          <button key={i} onClick={() => command("visit", e.region)}>
            <small>
              第 {1 + Math.floor(e.tick / 240)} 年 · {v.map![e.region].name}
            </small>
            {e.text}
          </button>
        ))}
        {!log?.length && (
          <small>
            {mode
              ? "静候新地显现与宗门兴衰。"
              : v.fantasy
                ? "本月委托结算后将在此记录。"
                : "等候第一位远行的门人。"}
          </small>
        )}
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
  if (state.guild) return <Roster v={v} follow={follow} />;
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
              {d.life?.office} · {d.name} · {d.life?.age} 岁
            </strong>
            <span>
              {rank(d)} · {d.life?.nature} ·{" "}
              {["药师", "司水", "修行", "丹师", "修行"][d.life?.duty ?? 4]} ·
              悟性 {d.life?.talent}　师承 {d.life?.master || "开山一代"}　
              {d.life?.method || "尚未成法"}　{d.life?.relic}
            </span>
            {d.life?.path.length ? (
              <small>{d.life.path.join("　")}</small>
            ) : null}
            <small className="kinship">
              {state.bonds
                ?.filter((b) => b.a === d.life?.uid || b.b === d.life?.uid)
                .map((b) => {
                  const uid = b.a === d.life?.uid ? b.b : b.a;
                  const other = state.disciples.find(
                    (m) => m.life?.uid === uid,
                  );
                  return (
                    <span
                      key={uid}
                      title={"第 " + (1 + Math.floor(b.since / 240)) + " 年起"}
                    >
                      {b.label} · {other?.name}
                    </span>
                  );
                })}
            </small>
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
            　第 {a.tick} 步{a.cause || "寿尽"}。
            {a.master && "师从" + a.master + "。"}
            {a.relic} {a.method} 传给 {a.heir}。
          </div>
        ))}
        {!state.retired?.length && <small>山中尚无故人。</small>}
      </div>
      <details className="manual">
        <summary>修行境界 · 寿元与突破条件</summary>
        <p>
          炼气共十三层。年满 28
          岁且修至圆满，消耗一泉一丹筑基。每年按悟性、修行与传功等积累修为。达到年限与修为要求后尝试渡劫。丹药先用行囊，再用公库。
        </p>
        {v.ranks?.names.map((name, i) => (
          <p key={name}>
            {name} · {v.ranks!.span[i] ? v.ranks!.span[i] + " 岁" : "无寿限"}　
            {i === 7
              ? "与天地同寿"
              : `至少 ${v.ranks!.years[i]} 年、${v.ranks!.need[i]} 修为、${v.ranks!.cost[i]} 丹 → ${v.ranks!.names[i + 1]}`}
          </p>
        ))}
        <p>炼虚至大乘每五百年遇大天劫，耗三丹护体可降低陨落风险。</p>
      </details>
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
  const touring = React.useRef(v.prefs.tour);
  touring.current = v.prefs.tour;
  const [hover, setHover] = useState<number | null>(null);
  const [tools, setTools] = useState(false);
  const [links, setLinks] = useState(false);
  const [pending, setPending] = useState<{
    region: number;
    uid: number;
    seed?: number;
  } | null>(null);
  const [page, setPage] = useState(0);
  useEffect(() => {
    setCamera(locate(v.prefs.anchor, 1));
    setHover(null);
    setPage(0);
  }, [v.seed, v.region, v.prefs.anchor, v.world?.state.land?.era]);
  useEffect(() => {
    if (!v.interactive) {
      setHover(null);
      setTools(false);
      setLinks(false);
      setPending(null);
    }
  }, [v.interactive]);
  const world = v.world;
  const ds = world?.state.disciples ?? [];
  useEffect(() => {
    if (!pending || pending.region !== v.region) return;
    if (pending.seed === v.seed) {
      const i = ds.findIndex((d) => d.life?.uid === pending.uid);
      if (i >= 0) {
        setCamera({ ...home, zoom: 2, track: i });
        setHover(null);
        setPage(0);
      }
    }
    setPending(null);
    setLinks(false);
  }, [v.region, pending, v.seed]);
  const target = camera.track === null ? undefined : ds[camera.track];
  const previous = React.useRef<{ index: number | null; uid?: number }>({
    index: null,
  });
  useEffect(() => {
    previous.current = { index: null };
  }, [v.seed, v.region]);
  useEffect(() => {
    if (
      camera.track !== null &&
      previous.current.index === camera.track &&
      previous.current.uid !== target?.life?.uid
    ) {
      setCamera(home);
      setHover(null);
      setPage(0);
    }
    previous.current = { index: camera.track, uid: target?.life?.uid };
  }, [camera.track, target?.life?.uid]);
  const site =
    v.prefs.tour && v.tourSite != null
      ? landmarks(world?.state.land)?.[v.tourSite]
      : undefined;
  const lead =
    v.closeup?.uid == null
      ? -1
      : ds.findIndex((d) => d.life?.uid === v.closeup!.uid && !d.life.away);
  const current = v.closeup
    ? lead >= 0
      ? { center: ds[lead].x, track: lead, zoom: 2 }
      : locate(v.closeup.x, v.closeup.cue === "兽患" ? 2 : 1)
    : v.prefs.tour
      ? site
        ? locate(site.x, 2)
        : home
      : target
        ? { ...camera, center: target.x }
        : camera;
  useEffect(() => {
    if (v.prefs.tour) {
      setCamera(home);
      setHover(null);
      setPage(0);
    }
  }, [v.prefs.tour]);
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
    if (touring.current) {
      touring.current = false;
      act("hold");
    }
    setCamera(c);
    setPage(0);
    setHover(null);
    setTools(false);
    setLinks(false);
  };
  const enabled = !!v.interactive;
  const headline = v.bulletin;
  return (
    <div className={"floating " + (enabled ? "active" : "")}>
      {enabled && (
        <div className="dock">
          <div className="rail">
            <button
              className="crossing"
              onClick={() => command("theme", v.fantasy ? 0 : 1)}
              title="保存并切换世界观"
            >
              {v.fantasy ? "去方寸仙土" : "去咫尺奇境"}
            </button>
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
            <button
              aria-pressed={v.prefs.tour}
              title="恢复穿透后自动游览各地"
              onClick={() => act("tour")}
            >
              巡游
            </button>
            <button
              aria-pressed={v.prefs.broadcast}
              title="恢复穿透后显示各地事件"
              onClick={() => act("broadcast")}
            >
              播报
            </button>
            {headline && v.map?.[headline.region]?.name === headline.source && (
              <button
                className="visit-news"
                title={headline.text}
                onClick={() => {
                  setTools(false);
                  setLinks(false);
                  if (headline.region !== v.region)
                    command("visit", headline.region);
                  else jump(home);
                  if (headline.uid)
                    setPending({
                      region: headline.region,
                      uid: headline.uid,
                      seed: v.seed,
                    });
                }}
              >
                去现场 · {headline.source}
              </button>
            )}
            <button
              aria-pressed={links}
              onClick={() => {
                setLinks(!links);
                setTools(false);
              }}
            >
              牵挂
            </button>
            {landmarks(land)?.map((s) => (
              <button key={s.kind} onClick={() => jump(locate(s.x))}>
                {s.name}
              </button>
            ))}
            <button
              onClick={() => jump({ ...current, zoom: (current.zoom % 3) + 1 })}
            >
              {current.zoom}×
            </button>
            <button
              aria-pressed={tools}
              onClick={() => {
                setTools(!tools);
                setLinks(false);
              }}
            >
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
            ) : links ? (
              <>
                <b>前往跟随</b>
                {v.links?.length ? (
                  v.links.map((a) => (
                    <button
                      key={a.region + "." + a.uid}
                      onClick={() => {
                        setPending({ ...a, seed: v.seed });
                        if (a.region !== v.region) command("visit", a.region);
                        else if (v.prefs.tour) act("hold");
                      }}
                    >
                      {a.name} · {v.map![a.region].name}
                    </button>
                  ))
                ) : (
                  <small>跟随后点「关注」，就能从此处跨地查看。</small>
                )}
              </>
            ) : tools ? (
              <>
                <Roles v={v} command={command} />
                <Orders
                  desktop
                  key={[v.seed, v.region, land?.era].join("-")}
                  v={v}
                  command={command}
                />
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
                      {d.name} · {v.fantasy ? d.life?.office : rank(d)} ·{" "}
                      {d.life?.away ? "历练" : d.task}
                      {d.life?.wish?.goal && " · 想" + d.life.wish.goal}
                    </strong>
                    {camera.track !== null && d.life && (
                      <button
                        onClick={() => command("watch", v.region, d.life!.uid)}
                      >
                        {v.watching?.includes(d.life.uid) ? "已关注" : "关注"}
                      </button>
                    )}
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
            <em>
              {season(world!.tick)}
              {v.prefs.weather ? " · " + weather(v) : ""} ·{" "}
              {Math.floor(world!.tick / 240) + 1}年
            </em>
            {v.prefs.tour && (
              <b className="tour-label">
                {enabled
                  ? "巡游暂停"
                  : v.closeup
                    ? "现场 · " + v.closeup.cue
                    : (site?.name ?? "巡游 · 全景")}
              </b>
            )}
          </div>
        )}
        {!enabled && v.prefs.broadcast && v.bulletin && (
          <aside
            className={"bulletin" + (v.fantasy ? " fantasy" : "")}
            aria-label="事件播报"
          >
            <div>
              <strong>{v.bulletin.kind}</strong>
              <b>{v.bulletin.source}</b>
              <time>
                第 {1 + Math.floor(v.bulletin.tick / 240)} 年 ·{" "}
                {1 + Math.floor((v.bulletin.tick % 240) / 20)} 月
              </time>
            </div>
            <p>{v.bulletin.text}</p>
          </aside>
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
