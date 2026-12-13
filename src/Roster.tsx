import React from "react";
import type { View } from "./model";

export function Roster({
  v,
  follow,
}: {
  v: View;
  follow: (i: number) => void;
}) {
  const state = v.world!.state,
    g = state.guild!;
  return (
    <div className="atlas">
      <div className="strip">
        <h2>{state.land?.name} · 公会</h2>
        <strong>
          公库 {g.gold} 金　声望 {g.renown}　龙盟 {g.pacts} / 5
        </strong>
      </div>
      <section className="dispatch">
        <b>{v.quest}</b>
        <p>
          {g.party.map((i) => g.names[i]).join("　·　")}　
          {20 - (v.world!.tick % 20)} 步后结算
        </p>
        <small>
          {g.reason
            ? (g.success ? "上月达成" : "上月受挫") + " · " + g.reason
            : "三人小队首次集结中"}
        </small>
      </section>
      <div className="roster">
        {state.disciples.map((d, i) => {
          const m = g.members[i];
          return (
            <button key={d.life!.uid} onClick={() => follow(i)}>
              <strong>
                {d.name} · {d.life?.nature}
              </strong>
              <em>{g.party.includes(i) ? "出勤" : d.task}</em>
              <div>{d.life?.office}</div>
              <small>
                {d.life?.age} 岁 · 经验 {m.experience} · 疲劳 {m.fatigue}/5 ·
                出勤 {m.runs}
              </small>
              {d.life?.master && <small>兼修导师　{d.life.master}</small>}
            </button>
          );
        })}
      </div>
      <details className="manual">
        <summary>公会规则</summary>三人小队每月结算一次。积累 18
        经验后进阶，此后与拥有至少 8
        经验的另一职业成员同行时，可花五金兼修。声望满八后每六个月有机会求取龙盟。五重誓约集齐后，云海、金枝岛与星门的委托开放。
      </details>
    </div>
  );
}
