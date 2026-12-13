import React, { useState } from "react";
import type { View, Entry } from "./model";
import { places } from "./camera";
import { rank, landmarks, dormant } from "./model";
import { journalEntries, nearestSite } from "./history";
import "./journal.css";

export function Journal({
  follow,
  world,
  ranks,
  person,
  visit,
  away,
}: {
  follow: (i: number) => void;
  world: NonNullable<View["world"]>;
  ranks: View["ranks"];
  person: number | null;
  visit: (x: number) => void;
  away: View["away"];
}) {
  const [mode, setMode] = useState<"recent" | "milestones" | "away">("recent");
  const [location, setLocation] = useState("");
  const { disciples, water, herbs, pills, events, milestones } = world.state;
  const d = person === null ? undefined : disciples[person];
  const land = world.state.land;
  const guild = world.state.guild;
  const member = person === null ? null : guild?.members[person];
  const sites = landmarks(land) ?? places;
  const step = d?.life?.stage ?? 0;
  const span = d?.founded ? ranks?.span[step] : 85 + 2 * (d?.life?.talent ?? 0);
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
      {d?.life?.wish?.goal && (
        <div className="wishline">
          <b>{d.life.wish.temperament}</b>　心愿 · {d.life.wish.goal}　
          {d.life.wish.progress} / {d.life.wish.limit}　
          <small>已如愿 {d.life.wish.fulfilled} 次</small>
        </div>
      )}
      {d?.life && (
        <div className="kinbar">
          {d.life.house?.founder ? (
            <span>
              {d.life.house.name}一脉 · 第 {d.life.house.generation} 代　承自{" "}
              {d.life.house.previous}
              {d.life.house.elder && " · 抚育者 " + d.life.house.elder}
            </span>
          ) : (
            <span>本代立家 · {d.name}</span>
          )}
          {world.state.bonds
            ?.filter((b) => b.a === d.life!.uid || b.b === d.life!.uid)
            .map((b) => {
              const other = b.a === d.life!.uid ? b.b : b.a,
                j = disciples.findIndex((a) => a.life?.uid === other);
              return j < 0 ? null : (
                <button
                  key={other}
                  onClick={() => follow(j)}
                  title={
                    "第 " + (1 + Math.floor(b.since / 240)) + " 年起 · 点击跟随"
                  }
                >
                  {b.label} · {disciples[j].name} {b.score > 0 ? "+" : ""}
                  {b.score}
                </button>
              );
            })}
        </div>
      )}
      {guild ? (
        d && member ? (
          <div className="personal">
            <strong>
              {d.life?.nature} · {d.life?.office}
            </strong>
            <span>
              {d.life?.age} 岁　经验 {member.experience}　疲劳 {member.fatigue}
              /5
            </span>
            <span className="reason">{d.reason}</span>
          </div>
        ) : (
          <div className="resources">
            <span>公库 {guild.gold} 金</span>
            <span>龙盟 {guild.pacts}/5</span>
            <span>
              小队　{guild.party.map((i) => guild.names[i]).join(" · ")}
            </span>
            <span>{20 - (world.tick % 20)} 步后结算</span>
          </div>
        )
      ) : d ? (
        <div className="personal">
          <span>
            {d.life?.office} · {rank(d)} ·{" "}
            {d.founded
              ? step === 7
                ? "与天地同寿"
                : d.life?.merit + " / " + ranks?.need[step]
              : d.level >= 13
                ? "圆满"
                : d.progress + " / 100"}
          </span>
          <span>
            寿元 {d.life?.age} / {span || "无尽"} 岁 · 行囊 {d.life?.pouch} 丹 ·
            精力 {d.energy}/4
          </span>
          <span className="reason" title="出发时的决定">
            {d.life?.away
              ? "正在山外历练，行程见山河。"
              : d.reason || "接续旧档，完成当前行动后开始记录缘由。"}
          </span>
          {ranks && (
            <small>
              {!d.founded
                ? "炼气十三层、年满 28 岁，需一泉一丹筑基"
                : step === 7
                  ? "真仙驻世"
                  : `下一境 ${ranks.names[step + 1]} · 在境 ${d.life?.years} / ${ranks.years[step]} 年 · 渡劫需 ${ranks.cost[step]} 丹${step >= 4 ? " · 每五百年有大天劫" : ""}`}
            </small>
          )}
        </div>
      ) : dormant(land) ? (
        <div className="resources">
          {land?.kind} · {land?.population} 人　
          {land?.kind === "荒野"
            ? "散修逐灵脉而来，等待开山。"
            : "山门已散，静候后来人。"}
        </div>
      ) : (
        <div className="resources">
          <span title="丰水期每 24 步回泉，枯水期每 90 步回泉">
            {world.state.dry ? "枯水" : "丰水"} · 灵泉 {world.state.spring} / 3
          </span>
          <span>田水　{water} / 6</span>
          <span>药材　{herbs} 株</span>
          <span>公库　{pills} 丹</span>
          <span>
            人口 {land?.population} · 关键人物 {disciples.length}
          </span>
        </div>
      )}
      {world.state.tales?.some((t) => !d || d.life?.uid === t.uid) && (
        <details className="manual taleBook">
          <summary>
            {d ? "此人的故事" : "本地故事"} ·{" "}
            {
              world.state.tales.filter((t) => !d || d.life?.uid === t.uid)
                .length
            }{" "}
            段
          </summary>
          {world.state.tales
            .filter((t) => !d || d.life?.uid === t.uid)
            .map((t) => (
              <article key={t.uid + "-" + t.start}>
                <strong>
                  {t.actor} · {t.topic}
                </strong>
                　<small>{t.finished ? "已落幕" : "待续"}</small>
                {t.turns.map(([at, line]) => (
                  <p key={at}>
                    <time>
                      第 {Math.floor(at / 240) + 1} 年 ·{" "}
                      {1 + Math.floor((at % 240) / 20)} 月
                    </time>
                    　{line}
                  </p>
                ))}
              </article>
            ))}
        </details>
      )}
      <div className="journalBar">
        <button
          aria-pressed={mode === "recent"}
          onClick={() => setMode("recent")}
        >
          {d ? "个人行迹" : guild ? "公会近况" : "山中近况"}
        </button>
        <button
          aria-pressed={mode === "milestones"}
          onClick={() => setMode("milestones")}
        >
          {guild ? "冒险纪要" : "修炼纪要"}
        </button>
        {away && away[1] > away[0] && (
          <button
            aria-pressed={mode === "away"}
            title="查看上次收起面板或推演期间仍保留的记录"
            onClick={() => setMode("away")}
          >
            期间回顾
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
            {guild
              ? "此处暂无对应记录。"
              : mode === "away" || location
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
