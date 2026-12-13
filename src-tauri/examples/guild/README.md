# 奇幻世界 · 公会周志实验

这个示例始于 0.1.1，沿用 `world::World` 和 `Rules`。与桌面应用共用公会规则，回放独立运行，不读写 SQLite。正式桌面玩法见 [星桥纪行](../../../FANTASY.md)。

在仓库根目录执行下列命令，生成可直接在浏览器中打开的单文件回放。

```powershell
cargo test --release --manifest-path src-tauri/Cargo.toml --example guild
cargo run --release --manifest-path src-tauri/Cargo.toml --example guild -- guild.html
```

三个种子各模拟 104 周，每周挑三名成员。看任务需求、家乡优势和疲劳如何影响队伍表现。达到 18 经验后进阶，之后同行的异职成员拥有至少 8 经验且公库足够时，可花五金兼修该职业。兼修可以补足新委托的职业要求。声望解锁古龙委托，五重誓约开放三条新航路。

当前九人名册含八个种族，六个基础职业各有两条进阶路线，每人最多兼修一职。职业分配和行动结果随种子变化，名字与种族固定。回放仅用于观察，所有周次由 Rust 预先模拟，浏览器中没有写档、实时推演或玩家干预。
