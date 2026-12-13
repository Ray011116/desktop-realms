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
          公库 {g.gold} 金　声望 {g.renown}　兽患 {g.danger} / 10　龙盟{" "}
          {g.pacts} / 5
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
          const best = g.pairs[i].indexOf(Math.max(...g.pairs[i]));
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
              <small>
                {m.gift} · {m.retires} 岁退役{" "}
                {g.pairs[i][best] >= 3 &&
                  " · 搭档 " + g.names[best] + " ×" + g.pairs[i][best]}
              </small>
              {d.life?.master && <small>兼修导师　{d.life.master}</small>}
              {d.life?.relic && <small>{d.life.relic}</small>}
            </button>
          );
        })}
      </div>
      <details className="manual">
        <summary>退役名册 · {g.alumni.length} 人</summary>
        {g.alumni.map((a) => (
          <p key={a.uid}>
            第 {1 + Math.floor(a.tick / 240)} 年 · {a.name} · {a.job} · {a.runs}{" "}
            次委托，{a.years} 岁退役，手札传给 {a.heir}。
          </p>
        ))}
      </details>
      <details className="manual">
        <summary>公会规则</summary>三人小队每月结算一次。积累 18
        经验后进阶，此后与拥有至少 8
        经验的另一职业成员同行时，可花五金兼修。声望满八后每六个月有机会求取龙盟。五重誓约集齐后，云海、金枝岛与星门的委托开放。
        <p>
          会长可定下月组队方针。休养减少疲惫成员出勤，育新优先新人，远征把补给预算从三金提高到五金。巡防降低兽患，公会建筑升阶增加成功机会。兽患达七时会优先处理魔兽委托。
        </p>
      </details>
    </div>
  );
}
