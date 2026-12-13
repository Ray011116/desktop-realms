import React from "react";
import { Archive } from "./Archive";
import type { View, Command } from "./model";

export function Stories({
  v,
  command,
  follow,
}: {
  v: View;
  command: Command;
  follow: (area: number, uid: number) => void;
}) {
  const [from, to] = v.away ?? [0, 0];
  const during = (e: { tick: number }) => e.tick > from && e.tick <= to;
  const stories = v.watches ?? [];
  const recap = [
    ...(v.history ?? []),
    ...stories.flatMap((s) =>
      s.entries.map((e) => ({ ...e, text: s.name + " · " + e.text })),
    ),
  ]
    .filter(during)
    .sort((a, b) => b.tick - a.tick);
  return (
    <div className="atlas stories">
      <div className="strip">
        <h2>牵挂 · {stories.length} / 12</h2>
        <small>每人独立保留最近 36 条要事</small>
      </div>
      {to > from && (
        <details className="manual" open>
          <summary>
            收起或推演期间 · 第 {from} 至 {to} 步 · 留存 {recap.length} 件要事
          </summary>
          <div className="ledger">
            {recap.map((e, i) => (
              <button key={i} onClick={() => command("visit", e.region)}>
                <small>
                  第 {1 + Math.floor(e.tick / 240)} 年 · {v.map![e.region].name}
                </small>
                {e.text}
              </button>
            ))}
          </div>
        </details>
      )}
      {!stories.length && (
        <section className="blank">
          <h2>想记住哪位{v.fantasy ? "旅人" : "门人"}？</h2>
          <p>
            在{v.fantasy ? "观旅" : "观山"}
            点选人物，再点「关注」。离开这里或切换地区后，仍能查阅他的经历。
          </p>
        </section>
      )}
      <div className="storyGrid">
        {stories.map((s) => (
          <article key={s.region + "." + s.uid}>
            <div className="strip">
              <strong>
                {s.name} · {s.end || v.map![s.region].name}
              </strong>
              <div className="tools">
                {!s.end && (
                  <button onClick={() => follow(s.region, s.uid)}>
                    前往跟随
                  </button>
                )}
                <button
                  className="text"
                  onClick={() => command("watch", s.region, s.uid)}
                >
                  取消关注
                </button>
              </div>
            </div>
            <small>
              第 {1 + Math.floor(s.since / 240)} 年于{s.home}关注
            </small>
            <div className="ledger">
              {s.entries.map((e, i) => (
                <p key={i}>
                  <time>第 {1 + Math.floor(e.tick / 240)} 年</time>　{e.text}
                </p>
              ))}
              {!s.entries.length && <p>尚无要事，静候下一次转折。</p>}
            </div>
          </article>
        ))}
      </div>
      <Archive key={String(v.fantasy) + "-" + v.seed} v={v} follow={follow} />
    </div>
  );
}
