# AGENTS.md — Smooth

Smooth 是用 Rust 编写的 Windows 11 原生 shell：玻璃岛浮条 + 可展开成各种面板的 pill，替代任务栏、开始菜单、Alt+Tab 与快捷设置。单个 `smooth.exe`，无浏览器内核、无后台服务、无账号。当前版本 0.6.0（早期阶段）。

> 以下内容于 2026-12-27 依据仓库代码、`Cargo.toml`、`.github/workflows/*`、`CONTRIBUTING.md`、`docs/DESIGN.md` 核对；未在文中标「待确认」的均为已验证事实。

## Fork 与上游同步

- **上游（原项目）**：`https://github.com/fursonek/smooth`。**本仓库是 fork**：`origin` 为 `https://github.com/clu-sh/smooth.git`，只推送到 `origin`。
- 当前长期分支：`feature/1.1`（fork 自己的改动与上游版本合在此分支）；`main` 跟踪 `origin/main`，保持与上游同步，不在上面堆 fork 专属提交。
- 从 v0.6.0 起上游已自带完整多语言架构（`crates/core/src/lang/*.txt`，含简体中文 `zh-cn.txt` 与繁体中文 `zh-tw.txt`）；此前 fork 自加的中文补丁已由上游实现取代，只保留下游需要的内容（如本文件）。
- **同步上游步骤**：
  1. 首次配置上游 remote（已存在可跳过）：`git remote add upstream https://github.com/fursonek/smooth.git`。
  2. 获取上游：`git fetch upstream`。
  3. 切到 `feature/1.1` 并合入上游 `main`：`git merge upstream/main`（或用 `git rebase upstream/main` 保持线性历史，但已推送的分支需谨慎）。
  4. 检查冲突：`git status --short --branch`、`git diff --name-only --diff-filter=U`。多语言、i18n、配置等冲突以上游新架构为准，保留 fork 专属文件（如 `AGENTS.md`），不要用旧实现覆盖上游重构；合并前需读 `crates/core/src/i18n.rs` 与 `CONTRIBUTING.md`「Languages」确认当前翻译格式。
  5. 验证：`cargo fmt --all --check`、`RUSTFLAGS=-Dwarnings cargo clippy --workspace --all-targets --locked --keep-going`、`cargo test --workspace --locked`；UI/多语言改动用 `--render settings-general out.png zh-cn`、`... zh-tw` 与 `pl` 出图核对。
  6. 提交合并（`git commit`），推送到 fork 的 `feature/1.1`：`git push origin feature/1.1`。
  7. `main` 同步上游：`git checkout main`、`git merge --ff-only upstream/main`、`git push origin main`。
- 注意：程序自动更新检查指向 `crates/core/src/release.rs` 的 `REPO = "fursonek/smooth"`，上游发版即会提示 fork 用户下载上游版本；如需让 fork 发布自己的版本，需同时评估该常量与发布工作流。

## 先读文档

- `docs/DESIGN.md`：架构地图与五条硬规则，改动前必读。
- `CONTRIBUTING.md`：提交前检查、发布步骤。
- `README.md`：用户功能、隐私边界、已知限制。
- `CHANGELOG.md`：发布说明（同时是程序内更新文案）。
- `crates/<crate>/src/` 各文件首部 `//!` 注释：模块职责速查。
- `film/README.md`：宣传片/横幅构建（可选子项目）。

## 代码结构（Cargo workspace，`members = ["crates/*"]`）

| crate | 职责 | 边界 / 许可 |
| --- | --- | --- |
| `smooth-motion` | 可中断弹簧、动效 token | 无依赖；MIT OR Apache-2.0 |
| `smooth-shapes` | 颜色、壁纸调色板、矩形 | 仅依赖 `serde`；MIT OR Apache-2.0 |
| `smooth-compose` | Windows 合成器上的玻璃、阴影、文字、弹簧、动效、窗口缩略图 | 依赖 shapes/motion/windows；MIT OR Apache-2.0 |
| `smooth-core` | 不询问 Windows 的全部决策：配置、日期、搜索、解析器、计划限额、窗口归属等 | 禁止 Windows/OS 代码；GPL-3.0-only |
| `smooth-platform` | 对 Windows 的封装：窗口、按键、音频、媒体、网络、通知、任务栏、托盘、SQLite 等 | 不知道界面；GPL-3.0-only |
| `smooth-shell` | 程序本体，二进制名 `smooth`：`state`/`views`/`input`/事件循环/渲染/安装/更新 | GPL-3.0-only |

## 开发要点

- **五条硬规则**（`docs/DESIGN.md`）：
  - 任务栏永远可恢复：隐藏前先把原状态写入 `taskbar.txt`；guard 进程（`--watch`/`--guard`）与下次启动或 `smooth --restore` 兜底。
  - 空闲不干活：主线程睡在 `GetMessageW`，没有动画帧和无谓轮询；必须轮询的（CPU/内存/磁盘/网络）只在显示时采样。
  - 动画交给合成器：程序只给目标值，Windows 合成器自行插值；瞬时定位用 `glass::put`，同值不启动弹簧（`docs/DESIGN.md`「Movement」）。
  - 能脱离 Windows 决定的逻辑放 `smooth-core` 并配测试。
  - 不向其他进程注入代码、不 hook、不改系统文件、不需要管理员权限。
- **分层**：`compose` 不知道 shell；`platform` 不绘制；`core` 不含 Windows。跨层职责按此判断放哪。
- **事件循环**（`shell/src/app.rs`、`win.rs`）：窗口过程只记录事件，不重入；主线程单一可变 `App`，无锁；慢操作（文件、网络、图标、声音、媒体）放工作线程，经 `Post` 闭包或消息回报（`platform/src/lib.rs`、`shell/src/jobs.rs`）。
- **视图与绘制**：视图是 `fn(&mut Ui)`（`shell/src/ui.rs`），绘制同时记录可点击 `Spot`、无障碍名称与动画声明，没有 widget 树；视图只读 `State`，点击返回 `Act`（`state.rs`），由 `acts.rs` 执行。
- **重绘**：一切状态变化按 `views/mod.rs` 的 `topic` 位标记，只重绘关心该 topic 的 surface；长列表在 `surface.rs` 按 480px 条带仅绘制可见附近。
- **绘制后端**：Direct2D 设备为 WARP（软件光栅），画到 composition surface；设备随时可能丢失，一切必须可重建（`compose/src/gfx.rs`）。
- **键盘钩子**：`platform/src/keys.rs` 独立线程 + 小状态机，逐键测试；钩子内不能做别的事，释放事件必须回到按下时的去向。
- **`unsafe`**：仅限 `platform`、`compose` 及 `shell` 少数窗口/COM 互操作文件，贴近实际调用处。
- **工具链**：edition 2021，`rust-version = "1.90"`；`windows` 与 `windows-core` 固定 `=0.62.2`（0.100+ 重排了 Win32 API，勿顺手升级）。
- **格式**：`rustfmt.toml` 设置 `max_width = 200`、`use_small_heuristics = "Max"`；`.gitattributes` 强制文本 LF。
- **界面文案**：一律通过 `tr("English key")`（`core/src/i18n.rs`）；英文即 key，其他语言在 `crates/core/src/lang/<code>.txt`（如 `pl.txt`、`zh-cn.txt`、`zh-tw.txt`），文件顶部 `@meta` 行声明名称、`@tags`、复数规则、日期/星期/月份与单位，其后每行 `English = 译文`。`tr()` 用 `{}` 占位（不要拼接句子）；复数用 `plural(n, "one", "many")`（译文在文件中以 `one|many` 为 key）；`span`/`exact` 等单位由 `@units` 决定。新增语言 = 复制 `lang/pl.txt` 并在 `i18n.rs` 的 `languages!` 中登记代码。`shell/src/search.rs` 的 `everything_has_a_translation` 会扫描 `shell/src/**/*.rs` 中的所有 `tr("…")`，`i18n::catalogs_are_whole` 校验每种语言键集与占位符齐全。
- **配置与数据**：`core/src/config.rs` 各节独立解析，坏字段回退默认，手改坏掉的 `config.toml` 另存 `config.broken.toml`；数据文件用 `store::write_atomic`（写 `.tmp` → `sync_all` → rename），损坏 JSON 另存 `.bad`。数据目录默认 `%LOCALAPPDATA%\Smooth`，可用 `SMOOTH_HOME` 覆盖，文件清单见 `docs/DESIGN.md`「Files」。
- **更新契约（旧版本依赖，勿改）**：release 资产名必须是 `smooth.exe`；`smooth --version` 必须输出 `Smooth x.y.z`；更新先写 `smooth.new.exe` 并校验 `--version` 与 SHA-256，再换名为 `smooth.old.exe`，由 `--handover` 守护新进程并在失败时回滚；从不自动安装，需用户点击。
- **隐私**：无遥测/账号；联网仅限 `README.md` 列出的功能（更新、天气、GitHub、日历、AI 限额地址）；剪贴板忽略密码管理器标记为私密的内容；T3 Code/Codex 数据只读且只取所需字段；Claude 登录信息只走 `gh`，Smooth 不接触 token。
- **依赖**：项目有意保持极少依赖，新增依赖需有理由。
- **视图扩展**：新增/修改视图时在 `shell/src/render.rs` 的 `pick()` 中提供假数据视图名，供截图与 film 使用。

## 构建与运行

- **前置环境**：Windows 11 x64、Rust stable（>=1.90）、Visual Studio C++ build tools。`build.rs` 用 `winresource` 嵌入图标/manifest，缺资源编译器时只警告「no icon」。
- **日常开发构建**：`cargo build -p smooth-shell --profile fast`；`fast` profile 继承 release 但无 LTO、`opt-level = 1`、`codegen-units = 16`、`incremental`，产物 `target\fast\smooth.exe`。
- **Release 构建**：`cargo build --release`（CI：`cargo build --release --locked -p smooth-shell`）；profile 为 `lto = "fat"`、`codegen-units = 1`、`opt-level = "s"`、`strip = true`。
- **开发运行**：`target\fast\smooth.exe --try`（与系统任务栏并存、不抢按键）。隐藏任务栏调试用 `smooth --restore` 兜底。
- **常用参数**：`--try`、`--quit`、`--restore`、`--install`、`--uninstall`、`--version`、`--render`；内部协议 `--guard`、`--watch`、`--strip`、`--handover`、`--claude-statusline` 勿随意改名/改语义。
- **调试环境变量**：`SMOOTH_HOME`（独立数据目录，可多份并行）、`SMOOTH_SCREEN=0` 或 `1,2`（仅用指定显示器，最多 32 个）、`SMOOTH_TEST=1`（不抢焦点/剪贴板，供自动检查）。
- **离线渲染**：`smooth.exe --render <view> out.png [light] [en|pl|zh-cn|zh-tw|…] [scale=1.5] [wall=picture.jpg] [accent=#rrggbb]`，语言参数取 `i18n::locales()` 中的代码；`smooth.exe --render layers <folder> <view>…` 拆层并输出 `layers.json`（视图可带值如 `pill-volume:0.4`、`search:timer 10`）。视图名以 `render.rs::pick` 为准：`bar`、`home`、`month`、`notes`、`start`、`search`、`clips*`、`shot`、`quick`、`wifi`、`sound`、`weather`、`switcher`、`update`、`settings-<page>`、`widget-<island>`、`pill-<mode>` 等。
- **平台探查**：`cargo run -p smooth-platform --example probe -- <part>`，如 `sys`、`wins`、`apps`、`icons`、`audio`、`media`、`net`、`power`、`stats`（完整列表见 `platform/examples/probe.rs`）。

## 测试与验证

- **提交前检查（与 CI 一致）**：`cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked --keep-going`、`cargo test --workspace --locked`；CI 设置 `RUSTFLAGS=-Dwarnings`，警告即失败。
- **本地快捷命令**：`cargo fmt --all`、`cargo clippy --workspace --all-targets`、`cargo test --workspace`。
- **测试分布**：`smooth-core` 以模块内 `#[cfg(test)]` 单元测试为主，另有 `crates/core/tests/garbage.rs` 对全部解析器（iCalendar、网络响应、release、计划限额、toast、快速添加、计算器、验证码、搜索、配置、文本框）喂随机损坏输入，要求不 panic、不超时；`motion`、`shapes`、`platform`、`shell` 模块内也有测试（如 `platform/src/keys.rs` 逐键测试、`shell/src/update.rs`、`shell/src/layout.rs`、`shell/src/overlay.rs`、`shell/src/views/*`）。
- **缺陷修复**：先在 `smooth-core` 写一个修复前会失败的测试，再修复；新逻辑优先下沉到 `core`。
- **UI 变更**：用 `--render` 出图对比，至少深色 + 浅色，并加 `pl` 检查波兰语长文案；文档截图位于 `docs/images/`。
- **性能检查**：改动定时器或动画后，观察空闲副本的 CPU 时间；主线程禁止阻塞操作。
- **任务栏相关改动**：必须验证任意时刻 `taskkill /F` 后任务栏都能恢复，保留 `--try` 与 `--restore` 路径。
- **锁文件**：依赖变动后运行 `cargo check` 更新 `Cargo.lock`；CI 使用 `--locked`。
- **未覆盖/硬件受限项**（`README.md`「Known limits」）：虚拟桌面与 Win+Tab、夜间模式/投屏、管理员窗口在前台时的 Win/Alt+Tab、触屏、IME、独占全屏游戏、ARM64；部分硬件（电池、笔记本亮度、加入 Wi-Fi 网络）仅用假数据测试。

## 发布流程

1. 在 `CHANGELOG.md` 顶部新增 `## x.y.z` 小节，内容即发布说明（程序只渲染标题、列表和普通句子）。
2. 把 `Cargo.toml` 的 `version` 改为同一版本并运行 `cargo check`，让 `Cargo.lock` 跟随。
3. 提交后打 tag `vx.y.z` 并推送 `main` 与 tag；`.github/workflows/release.yml` 会校验 tag、`Cargo.toml`、`CHANGELOG.md` 三者一致，跑测试、构建、校验 `--version` 并发布 `smooth.exe`。
4. 撤回发布只能删除 GitHub release 并发布更高版本，不要发更低版本（客户端不会回退）。

## film 子项目（可选，非 Cargo workspace）

- 依赖：Git Bash、Python（`numpy scipy pillow moderngl soundfile playwright`）、ffmpeg、Edge、显卡；需自备 `film/audio/kv-pool.mp3`（音乐 CC BY 4.0，发布时须保留署名）。
- 构建：先 `cargo build --release` 生成 `target/release/smooth.exe`，再在仓库根执行 `sh film/build.sh`；产物在 `film/out`，横幅同步到 `docs/images/banner.webp`。
- 快速预览：`python film/src/still.py a.png 960 2 1.0 b4.2 b17`（单帧）、`python film/src/proxy.py a.mp4 1280 6 b16 b28 film/audio/master.wav`（小样）。
