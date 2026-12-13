import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { View, Command } from "./model";

export type Slot = {
  seed: number;
  tick: number;
  name: string;
  watches: number;
  points: number;
  trashed: boolean;
};
export const recentStarts = (list: Slot[], current?: number) =>
  list
    .filter(
      (s) =>
        s.seed !== current &&
        !s.trashed &&
        s.tick <= 20 &&
        !s.watches &&
        !s.points,
    )
    .map((s) => s.seed);
const randomSeed = () => String(crypto.getRandomValues(new Uint32Array(1))[0]);
export function Library({ v, command }: { v: View; command: Command }) {
  const [open, setOpen] = useState(false),
    [bin, setBin] = useState(false);
  const [list, setList] = useState<Slot[]>([]),
    [picked, setPicked] = useState<number[]>([]);
  const [busy, setBusy] = useState(false),
    [error, setError] = useState("");
  const [confirm, setConfirm] = useState(""),
    [seed, setSeed] = useState(randomSeed);
  const items = list.filter((s) => s.trashed === bin);
  const starts = recentStarts(list, v.seed);
  const duplicate = list.find((s) => s.seed === Number(seed));
  function select(ids: number[]) {
    setPicked(ids);
    setConfirm("");
  }
  async function handle(operation: string) {
    if (busy) return;
    setError("");
    setBusy(true);
    try {
      const rows = await invoke<Slot[]>("manage", {
        seed: v.seed,
        fantasy: !!v.fantasy,
        operation,
        seeds: operation === "list" ? [] : picked,
      });
      setList(rows);
      select([]);
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  const verb = bin ? "彻底删除" : "移入回收站";
  return (
    <>
      <div className="strip">
        <h2>{v.fantasy ? "咫尺奇境" : "方寸仙土"}</h2>
        <small>第 {1 + Math.floor(v.world!.tick / 240)} 年 · 每年 240 步</small>
        <select
          aria-label="存档"
          value={v.seed}
          disabled={busy}
          onChange={(e) => command("switch", Number(e.target.value))}
        >
          {v.slots?.map((s) => (
            <option key={s} value={s}>
              种子 {s}
            </option>
          ))}
        </select>
        <button
          className="manage"
          aria-expanded={open}
          onClick={() => {
            setOpen(!open);
            select([]);
            setBin(false);
            if (!open) void handle("list");
          }}
        >
          世界管理 · {v.slots?.length}
        </button>
      </div>
      {open && (
        <section className="library">
          <p>
            种子决定开局的人物、地名和布局。只想挂机，保留一个世界就够了。另开一界会保存并暂停当前世界。
          </p>
          <div className="strip">
            <button
              aria-pressed={!bin}
              disabled={busy}
              onClick={() => {
                select([]);
                setBin(false);
              }}
            >
              我的世界
            </button>
            <button
              aria-pressed={bin}
              disabled={busy}
              onClick={() => {
                select([]);
                setBin(true);
              }}
            >
              回收站 · {list.filter((s) => s.trashed).length}
            </button>
            {!bin && (
              <button
                title="仅选不超过 20 步、无关注和留档的非当前世界"
                className="shortlist"
                disabled={busy || !starts.length}
                onClick={() => select(starts)}
              >
                勾选初开世界 · {starts.length}
              </button>
            )}
            {picked.length > 0 && (
              <button onClick={() => select([])} disabled={busy}>
                取消选择
              </button>
            )}
          </div>
          <small>
            {bin
              ? "恢复会找回该世界和全部留档。回收站不会自动清空。"
              : "初开指 20 步以内、无关注和留档。当前世界受保护，切换到别的世界后才能选中。"}
          </small>
          <div className="shelf">
            {items.map((s) => {
              const active = s.seed === v.seed;
              const tick = active ? v.world!.tick : s.tick;
              return (
                <label key={s.seed}>
                  <input
                    type="checkbox"
                    disabled={active || busy}
                    checked={picked.includes(s.seed)}
                    onChange={(e) =>
                      select(
                        e.target.checked
                          ? [...picked, s.seed]
                          : picked.filter((id) => id !== s.seed),
                      )
                    }
                  />
                  <strong>{s.name}</strong>
                  <span>种子 {s.seed}</span>
                  <span>
                    第 {Math.floor(tick / 240) + 1} 年 · {tick} 步
                  </span>
                  <small>
                    关注 {s.watches}　留档 {s.points}
                  </small>
                  {active && <b>当前</b>}
                </label>
              );
            })}
            {!busy && !items.length && !error && (
              <p>{bin ? "回收站为空。" : "还没有存档。"}</p>
            )}
          </div>
          {error && <p role="alert">{error}</p>}
          <div className="strip">
            {busy ? (
              <small>读取中…</small>
            ) : confirm === "remove" ? (
              <>
                <span>
                  {bin
                    ? "将永久删除所选 " +
                      picked.length +
                      " 个世界及其全部留档，无法撤销。"
                    : "将所选 " + picked.length + " 个世界移入回收站，可恢复。"}
                </span>
                <button
                  className="danger confirm-remove"
                  onClick={() => void handle(bin ? "purge" : "trash")}
                >
                  确认{verb}
                </button>
                <button onClick={() => setConfirm("")}>取消</button>
              </>
            ) : (
              <>
                {bin && (
                  <button
                    disabled={!picked.length}
                    onClick={() => void handle("recover")}
                  >
                    恢复所选
                  </button>
                )}
                <button
                  className="danger remove"
                  disabled={!picked.length}
                  onClick={() => setConfirm("remove")}
                >
                  {verb} · {picked.length}
                </button>
              </>
            )}
          </div>
          {!bin && (
            <details className="new-world" onToggle={() => setConfirm("")}>
              <summary>另开一界</summary>
              <div className="strip">
                <input
                  aria-label="新世界种子"
                  inputMode="numeric"
                  value={seed}
                  onChange={(e) => {
                    setConfirm("");
                    setSeed(e.target.value.replace(/\D/g, "").slice(0, 10));
                  }}
                />
                <button
                  onClick={() => {
                    setSeed(randomSeed());
                    setConfirm("");
                  }}
                >
                  换种
                </button>
                <button
                  className="start-world"
                  disabled={
                    busy || !seed || Number(seed) > 4294967295 || !!duplicate
                  }
                  onClick={() =>
                    confirm === "create"
                      ? command("create", Number(seed))
                      : setConfirm("create")
                  }
                >
                  {confirm === "create" ? "确认创建并进入" : "创建新世界"}
                </button>
                {confirm === "create" && (
                  <button onClick={() => setConfirm("")}>取消</button>
                )}
                <small>
                  {duplicate
                    ? duplicate.trashed
                      ? "此种子在回收站中，可先恢复。"
                      : "这个世界已存在，可直接切换。"
                    : "种子范围 0 ～ 4294967295"}
                </small>
              </div>
            </details>
          )}
        </section>
      )}
    </>
  );
}
