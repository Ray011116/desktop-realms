import React, { useState } from "react";
import type { View, Entry } from "./model";
import { places } from "./camera";
import { rank } from "./model";
import { journalEntries, nearestSite } from "./history";
import "./journal.css";

export function Journal({
  world,
  person,
  visit,
  away,
}: {
  world: NonNullable<View["world"]>;
  person: number | null;
  visit: (x: number) => void;
  away: View["away"];
}) {
  const [mode, setMode] = useState<"recent" | "milestones" | "away">("recent");
  const [location, setLocation] = useState("");
  const { disciples, water, herbs, pills, events, milestones } = world.state;
  const d = person === null ? undefined : disciples[person];
  const sites = world.state.land?.sites ?? places;
  const shown = journalEntries(
    events,
    milestones,
    person,
    location,
    mode,
    away,
    sites,
    d?.life?.uid,
  );
  return (
    <section className="journal">
      {d ? (
        <div className="personal">
          <span>
            {d.founded
              ? rank(d) +
                (d.life?.stage === 2
                  ? ""
                  : " · " + Math.min(100, d.life?.merit ?? 0) + "/100")
              : "炼气" +
                d.level +
                "层　" +
                (d.level >= 9 ? "圆满" : d.progress + " / 100")}
          </span>
          <span>
            {d.life?.age}岁 · 精力 {d.energy}/4
          </span>
          <span className="reason" title="出发时的决定">
            {d.life?.away
              ? "正在山外历练，行程见山河。"
              : d.reason || "接续旧档，完成当前行动后开始记录缘由。"}
          </span>
        </div>
      ) : (
        <div className="resources">
          <span title="丰水期每 24 步回泉，枯水期每 90 步回泉">
            {world.state.dry ? "枯水" : "丰水"} · 灵泉 {world.state.spring} / 3
          </span>
          <span>田水　{water} / 6</span>
          <span>药材　{herbs} 株</span>
          <span>成丹　{pills} 枚</span>
        </div>
      )}
      <div className="journalBar">
        <button
          aria-pressed={mode === "recent"}
          onClick={() => setMode("recent")}
        >
          {d ? "个人行迹" : "山中近况"}
        </button>
        <button
          aria-pressed={mode === "milestones"}
          onClick={() => setMode("milestones")}
        >
          修炼纪要
        </button>
        {away && away[1] > away[0] && (
          <button
            aria-pressed={mode === "away"}
            title="只看上次收起面板至重开之间仍保留的记录"
            onClick={() => setMode("away")}
          >
            离开期间
          </button>
        )}
        <select
          aria-label="记录地点"
          value={location}
          onChange={(e) => setLocation(e.target.value)}
        >
          <option value="">全部地点</option>
          {sites.map((p) => (
            <option key={p.x}>{p.name}</option>
          ))}
        </select>
        <small>点记录定位 · 近 60 条日常</small>
      </div>
      <div
        className="entries"
        key={mode + location}
        tabIndex={0}
        aria-label="行动记录"
      >
        {shown.length === 0 ? (
          <small className="empty">
            {mode === "away" || location
              ? "这里暂无符合条件的记录。"
              : mode === "recent"
                ? d
                  ? "近期没有此人的行迹，完成行动后会在这里记录。"
                  : "静候第一桩山中事。"
                : d
                  ? "近期没有此人的修炼纪要。进阶、渡劫或拜师时会留下记录。"
                  : "近期尚无修炼纪要。"}
          </small>
        ) : (
          shown.map((e: Entry, index) => {
            const age = Math.max(0, world.tick - e.tick);
            const site = nearestSite(e.site, sites);
            return (
              <button
                key={[e.tick, e.uid, e.who, index].join("-")}
                onClick={() => visit(site.x)}
                className={e.milestone ? "milestone" : ""}
              >
                <time title={"第 " + e.tick + " 步 · 常速每秒一步"}>
                  {age < 2 ? "刚刚" : age + " 步前"}
                </time>
                <span>{e.actor || disciples[e.who]?.name}</span>
                <span>{e.text}</span>
                <small>{site.name} ↗</small>
              </button>
            );
          })
        )}
      </div>
    </section>
  );
}
