import React, { useState } from "react";
import type { View } from "./model";

export function Guide({ view }: { view: View }) {
  const [open, setOpen] = useState(
    () => localStorage.getItem("firstLight") !== "read",
  );
  const toggle = () => {
    if (open) localStorage.setItem("firstLight", "read");
    setOpen(!open);
  };
  const land = view.world!.state.land!;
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
            点击山景里的人跟随。再点关注，牵挂页会留住他的故事。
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
