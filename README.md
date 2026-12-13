# 桌上仙山 · Immortal Peaks

Windows x64 桌面原型，0.1.0-alpha.5。青岚山附在任务栏上方，透明山景不接管鼠标。界面与像素素材均随程序本地加载。

[开发路线图](ROADMAP.md)

## 体验

在面板拖动山景、触控板横滑或 Shift 加滚轮横移。键盘方向键和 Home 在山景获得焦点时可用。点地点跳转，点人或姓名跟随。点击“定在桌面”后主窗口保存当前中心，桌面不跟着人自动移动。点“桌面设置”调节原来的显示选项。

启动 immortal-peaks.exe。面板可选显示器、山景高度（工作区的 8% 到 28%）、晨光或月色、置顶、全屏避让和省电。随昼夜使用本机时间，早六点切晨光，晚六点切月色。

- 收起面板或点关闭按钮会释放面板，世界继续运行。左键点系统托盘山形图标或再次运行 exe 可重新打开面板。右键菜单提供恢复默认和退出。
- 隐藏仙山仅停止桌面绘制。暂停仙山会同时停止日常模拟与动画。省电将目标帧率从 24 降至 8，不改变模拟速度。
- 常速每秒推进一步，另可切换到 5 倍或 10 倍，五人按分工、精力、可用水量和药材调整行动。许照采药、送药，陆遥取水、浇田，叶青炼丹。沈微和白露往返云台与经阁。行走和停留对应实际的行动状态。
- 设置即时保存，世界每 30 步和正常退出时保存。存档位置为 %LOCALAPPDATA%\com.ray011116.immortalpeaks\peaks.sqlite3。恢复默认可重置显示、速度和暂停状态，不重置世界。退出期间不推演。
- 目前只有青岚山场景。未实现完整人格、寿元、师承、传记或第二个世界。

点人后可查看他出发时的缘由、精力、修为和个人记录。保留最近 60 条日常及单独的进阶记录，点记录可定位事发地点。新档从炼气一层开始。升级从原有进度接续，历史不会倒填，旧版只读取自己的存档分支。

“离开期间”筛选上次收起面板到重开之间仍保留的记录。地点下拉框会筛选当前人物或全山的记录。速度默认 1 倍，收起后维持所选速度，退出后下次启动恢复常速。

丰水与枯水每 180 步交替。陆遥挑水灌田和炼气圆满后的闭关共用灵泉。闭关结算时再次核对余量。若只剩一份泉水且田水不超过三份，曾在云台许诺救田的弟子会让泉一次。晋入筑基需要一份灵泉和一枚护脉丹，筑基初期是当前进度上限。

## 本地开发

Windows、MSVC C++ 构建工具、WebView2 Runtime、Rust stable 和 Node.js 24。仓库根目录下执行以下命令。

```powershell
npm ci
npm run desktop
```

npm run dev 可单独浏览网页预览，使用示意路线。桌面控制、真实状态和数据库需要原生客户端。npm run release 构建本地可执行文件到 src-tauri/target/release/immortal-peaks.exe，未签名，无安装程序。

## 结构

- src-tauri/src/main.rs 负责托盘、窗口生命周期、时钟与界面同步。desktop.rs 负责 Windows 工作区和前台窗口检测。
- world.rs 定义可替换规则及带版本的世界状态。qinglan.rs 使用本地确定性逻辑，store.rs 管理 SQLite。
- src/paint.ts、scene.ts 负责像素绘制和 PixiJS 场景。main.tsx 是 React 设置面板。scripts/icon.mjs 生成托盘图标。

## 验证

```powershell
npm test
cargo test --release --manifest-path src-tauri/Cargo.toml
cargo clippy --release --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

以下原生检查使用独立应用标识。测试程序会显示窗口，切换显示器并自动退出，使用内存数据库。最后重新构建普通版本，避免把测试程序当成试玩版。

```powershell
npm run release -- --features smoke --config src-tauri/tauri.smoke.conf.json
.\src-tauri\target\release\immortal-peaks.exe
npm run release
```

实际全屏游戏、睡眠唤醒、热拔插、长时占用、干净系统和 Steam 客户端安装仍需专项测试。
