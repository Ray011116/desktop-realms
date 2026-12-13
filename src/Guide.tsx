import React, { useState } from "react";
import type { View } from "./model";

export function Guide({ view }: { view: View }) {
  const [open, setOpen] = useState(
    () => localStorage.getItem("firstLight" + view.fantasy) !== "read",
  );
  const toggle = () => {
    if (open) localStorage.setItem("firstLight" + view.fantasy, "read");
    setOpen(!open);
  };
  const land = view.world!.state.land!;
  if (view.fantasy)
    return (
      <aside className="guide">
        <div className="intro">
          <strong>咫尺奇境</strong>
          <span>
            {land.name} · 第 {1 + Math.floor(view.world!.tick / 240)} 年 ·{" "}
            {1 + Math.floor((view.world!.tick % 240) / 20)} 月
          </span>
          <button className="text" onClick={toggle}>
            {open ? "收起指引" : "玩法指引"}
          </button>
        </div>
        {open && (
          <div className="steps">
            <div>
              <b>一　跟随旅人</b>
              点名字或小人跟随，点「关注」把个人故事收进牵挂。
            </div>
            <div>
              <b>二　三人同行</b>每月 20
              步，公会根据职业、疲劳和当地经验选人出发。名册中可查转职与兼修。
            </div>
            <div>
              <b>三　穿行两界</b>按 {view.shortcut || "桌面交互"}{" "}
              切换交互，点「去方寸仙土」即可换世界。离开的世界会保存并暂停。
            </div>
          </div>
        )}
      </aside>
    );
  return (
    <aside className={"guide" + (open ? " expanded" : "")}>
      <div className="intro">
        <strong>{open ? "初入方寸仙土" : "方寸仙土"}</strong>
        <span>
          {land.name} · 第 {1 + Math.floor(view.world!.tick / 240)} 年 ·{" "}
          {season(view.world!.tick)}
        </span>
        <button className="text" aria-expanded={open} onClick={toggle}>
          {open ? "收起指引" : "玩法指引"}
        </button>
      </div>
      {open && (
        <div className="steps">
          <div>
            <b>一　选一位门人</b>
            点击桌景里的人跟随。再点关注，牵挂页会留住他的故事。
          </div>
          <div>
            <b>二　看一方山河</b>
            从门谱查师承，在山河查看邦交。推演十年可回看变化，推演前会留档。
          </div>
          <div>
            <b>三　放在桌边</b>收起面板后世界继续运转。用{" "}
            {view.shortcut || "托盘菜单"} 切换桌面交互，再次切回即可穿透。
          </div>
        </div>
      )}
    </aside>
  );
}
export function season(tick: number) {
  return ["春", "夏", "秋", "冬"][Math.floor(tick / 60) % 4];
}
