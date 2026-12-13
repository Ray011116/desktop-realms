import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { View, Life } from "./model";
import "./archive.css";

type Portrait = {
  region: number;
  name: string;
  uid: number;
  age: number;
  office: string;
  home: string;
  master: string;
  mentor: number;
  house: NonNullable<Life["house"]>;
  relic: string;
  wishes: number;
  events: [number, string][];
  end: [number, string] | null;
};
type Issue = {
  year: number;
  population: number;
  settlements: number;
  alliances: number;
  departures: number;
  lines: [number, string, string][];
};
type Almanac = { people: Portrait[]; issues: Issue[] };
const when = (tick: number) =>
  "第 " +
  Math.max(1, Math.ceil(tick / 240)) +
  " 年 · " +
  (1 + Math.floor(((Math.max(1, tick) - 1) % 240) / 20)) +
  " 月";
export function Archive({
  v,
  follow,
}: {
  v: View;
  follow: (i: number, id: number) => void;
}) {
  const [book, setBook] = useState<Almanac>(),
    [region, setRegion] = useState(v.region ?? 0),
    [issue, setIssue] = useState(0),
    [uid, setUid] = useState(0),
    [error, setError] = useState(""),
    [refresh, setRefresh] = useState(0),
    [page, setPage] = useState("年报");
  const year = Math.floor((v.world?.tick ?? 0) / 240);
  useEffect(() => {
    let cancelled = false;
    setError("");
    invoke<Almanac>("archive", { region, seed: v.seed, fantasy: !!v.fantasy })
      .then((data) => {
        if (!cancelled) setBook(data);
      })
      .catch((e) => {
        if (!cancelled) setError(String(e));
      });
    return () => {
      cancelled = true;
    };
  }, [region, v.seed, v.fantasy, refresh, year]);
  const current = book?.issues.find((i) => i.year === issue) ?? book?.issues[0];
  const hero = book?.people.find((d) => d.uid === uid) ?? book?.people[0];
  const choose = (i: number) => {
    setUid(0);
    setRegion(i);
    setPage("人物与家系");
    if (i !== region) setBook(undefined);
  };
  return (
    <section className="gazette">
      <header>
        <div>
          <small>岁时录　/　{v.fantasy ? "咫尺奇境" : "方寸仙土"}</small>
          <h2>{v.fantasy ? "远行者报" : "山河春秋"}</h2>
        </div>
        <div className="tools">
          {["年报", "人物与家系"].map((t) => (
            <button
              key={t}
              onClick={() => setPage(t)}
              aria-pressed={page === t}
            >
              {t}
            </button>
          ))}
          <button onClick={() => setRefresh((x) => x + 1)}>刷新</button>
        </div>
      </header>
      {error ? (
        <p role="alert">{error}</p>
      ) : !book ? (
        <p>正在翻阅…</p>
      ) : page === "年报" ? (
        current ? (
          <div>
            <div className="strip">
              <select
                aria-label="年报年份"
                value={current.year}
                onChange={(e) => setIssue(Number(e.target.value))}
              >
                {book.issues.map((e) => (
                  <option key={e.year} value={e.year}>
                    第 {e.year} 年 · 年末
                  </option>
                ))}
              </select>
              <span>
                聚落 {current.settlements}　人口 {current.population}　入盟地{" "}
                {current.alliances}　离任 {current.departures}
              </span>
            </div>
            <div className="annual">
              {current.lines.map(([id, name, news]) => (
                <button
                  key={id}
                  onClick={() => choose(id)}
                  title="查看当地人物与家系"
                >
                  <strong>{name}　›</strong>
                  {news}
                </button>
              ))}
            </div>
            <small>
              保留最近十二期。点地名查看该地区现在的人物和留存的前人。
            </small>
          </div>
        ) : (
          <p>到达下一个年末时出第一期。每年 240 步。</p>
        )
      ) : (
        <>
          <div className="strip">
            <select
              aria-label="传记地区"
              value={region}
              onChange={(e) => choose(Number(e.target.value))}
            >
              {v.map?.map((l, i) => (
                <option key={i} value={i}>
                  {l.name}
                </option>
              ))}
            </select>
            <small>
              按人物身份追溯，保留全世界最近 96 位离任者。旧档自升级后起记。
            </small>
          </div>
          <div className="portraitBook">
            <nav>
              {book.people.map((p) => (
                <button
                  key={p.uid}
                  aria-pressed={p.uid === hero?.uid}
                  onClick={() => setUid(p.uid)}
                >
                  {p.name} · #{p.uid}
                  {p.end ? " · 前人" : ""}
                </button>
              ))}
            </nav>
            {hero ? (
              <article>
                <div className="strip">
                  <strong>
                    {hero.name} · {hero.office}
                  </strong>
                  {!hero.end && (
                    <button onClick={() => follow(region, hero.uid)}>
                      到他身边
                    </button>
                  )}
                </div>
                <p>
                  {hero.home} · {hero.age} 岁　已如愿 {hero.wishes} 次　
                  {hero.relic}
                </p>
                <p>
                  {hero.house.name || hero.name}一脉 · 第{" "}
                  {hero.house.generation || 1} 代
                </p>
                <div className="tools">
                  {(
                    [
                      [hero.mentor, hero.master, "师承"],
                      [hero.house.predecessor, hero.house.previous, "前代"],
                      [hero.house.guardian, hero.house.elder, "抚育者"],
                      ...book.people
                        .filter((p) => p.house.predecessor === hero.uid)
                        .map((p) => [p.uid, p.name, "后继"]),
                    ] as [number, string, string][]
                  )
                    .filter(([, name]) => name)
                    .map(([id, name, title]) => (
                      <button
                        key={title + id}
                        disabled={!id || !book.people.some((p) => p.uid === id)}
                        onClick={() => setUid(id)}
                      >
                        {title} · {name}
                      </button>
                    ))}
                </div>
                {hero.events.map(([at, text], i) => (
                  <p className="lifeEvent" key={i}>
                    <time>{when(at)}</time>
                    {text}
                  </p>
                ))}
                {hero.end && (
                  <p className="lifeEvent">
                    <time>{when(hero.end[0])}</time>
                    {hero.end[1]}
                  </p>
                )}
              </article>
            ) : (
              <p>这里尚无人物档案。</p>
            )}
          </div>
        </>
      )}
    </section>
  );
}
