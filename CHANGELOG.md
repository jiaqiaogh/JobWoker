# 版本记录

规则:
- 每次改动只允许加一个小版本号(`0.1.0` → `0.1.1` → `0.1.2` ...),不跳版本
- 每个版本对应一个 git commit,记录改了哪些文件、改了多少行、commit 哈希值
- 想回滚到某个版本,直接 `git checkout <哈希值>`,或者 `git reset --hard <哈希值>`(回滚前确认当前改动已经提交或者不要了)

---

## v0.1.19 — 2026-12-19

- JOBS.tsx：移除30条模拟招聘及专用生成器，保留职位类型、分类、职位模板及 jobs 导出。
- postsStore.ts：初始模拟广场帖子3条→0条，保留发布及搜索接口。
- 不删除手动发布数据、不操作云端数据库；仅同步版本元数据。静态核对，编译及真机待验证。
- 基准：ba7878b8d0de67b6c9d6fe819f64a6002e3a7ef3。

---

## v0.1.18 — 2026-12-19

- 新增 lib/supabase.ts、lib/auth.tsx：统一官方客户端、认证、会话持久化和前后台刷新；新增 account 页面，地图和广场仅连接现有我的按钮。
- 保存数据库初始化 SQL；新增 Supabase SDK 和 URL polyfill，复用现有 AsyncStorage；锁文件依赖解析由现有 CI 流程完成。
- 招聘、生活、收藏数据仍保留原有路径；不迁移数据、不改变地图搜索和启动器行为。
- 基准：15daa60a05f5178ec33edc2bba642180d2002617。JSON 静态核对；依赖安装、编译、邮件验证和真机登录待验证。

---

## v0.1.17 — 2026-12-16

- WorkMap：取消地名搜索调用，保留州定位及实时计数；全文匹配职位，提交搜索后全国定位匹配图钉，单条放大、多条取范围。
- postsStore、Square：复用全文匹配，地图搜索可打开匹配广场帖子；现有帖子无坐标，不伪造图钉。州归属优先已存州代码，缺失时仅使用唯一近似州范围。
- LocationSearch 文件保留未调用；依赖不变。版本元数据同步，JSON及静态检查；编译、真机待验证。基准：15a147fed4fad27569837f6f396033ea83a9f697。

---

## v0.1.16 — 2026-12-16

- WorkMap：州按钮和地名搜索统一定位入口，立即更新 currentRegion 及工作数量；保留地图移动后的原有统计回调。
- LocationSearch：复用 expo-location 正反地理编码，50州中英文、常用中文别名及返回名称精确核对；不模糊跳转。同名候选受原生接口返回限制；中文覆盖不保证完整。
- 地名成功后不再将地名作为职位关键词；保留原职位搜索。州按钮自动滚动。依赖不变，版本元数据同步。
- 静态检查及 JSON 解析；编译、真机和地名覆盖待验证。基准：514721cff3a912473501390636b5d9fc9b955c00。

---

## v0.1.15 — 2026-12-16

- 品牌更名 YourWork（有活儿），仓库 jiaqiaogh/YourWork，更新桌面及 APP 显示名称、发布资产、更新地址、文档和版本元数据。
- 保留原 Expo 项目标识、应用标识、本地缓存路径及更新暂存协议，避免数据迁移；旧启动器需手动下载新 EXE。
- JSON 检查通过；编译及真机待验证。基准：b2811c1545b60ca301daeaff92effd6bc89451b3。

---

## v0.1.14 — 2026-12-16

- WorkMap：50州、工作、生活三行横向扁圆按钮，默认加州和全部工作，工作生活互斥，州切换调用现有 animateToRegion。
- 新增州级近似镜头数据；生活信息尚无坐标，切换时隐藏职位，不伪造图钉。
- WorkMap、Square 的 DOCK 改用 Ionicons，保留发布和导航；同步版本元数据。
- 静态核对50州及 JSON；编译、真机待验证。基准：bc5301a25e0f6fd0cdc3128ae4b86910133d3d8c。

---

## v0.1.13 — 2026-12-12

- WorkMap.tsx：三处 StyleSheet.absoluteFillObject 替换为 StyleSheet.absoluteFill，恢复地图和卡片绝对定位；不修改其他布局或业务逻辑。
- 同步版本元数据，依赖不变。静态检查通过；Windows 编译和 iPhone 地图显示待验证。
- 基准：cacee759b4eb3d02d740c2803b2887a5555b1fd9。

---

## v0.1.12 — 2026-12-12

- WorkMap.tsx：为现有 ClusterMap 增加 mapRef 回调，修复第三方组件调用未定义回调导致的渲染错误；保留 ref 和地图聚合、UI、业务逻辑。
- 仅上述一行业务代码及版本元数据变更；依赖声明不变。
- 验证：核对截图调用栈、基准源码及 JSON；Windows 编译、iPhone 真机及第二条错误日志待验证。
- 回滚基线：ab2c01a6d0a51b8cd078c838768b588a85a8685f。

---

## v0.1.11 — 2026-12-12

- 用户授权 SDK 54 → 57 迁移；对照 55、56、57 官方依赖表，最终依赖使用 SDK 57 官方推荐版本。
- Router 按官方 55→56 迁移规范调整主题及 Tab 类型/组件导入；地图聚合及业务逻辑不变。
- 移除已过时的架构配置，桌面 SDK 标识及官方 Expo Go URL 调用同步。
- CI 增加 SDK 依赖检查及 iOS bundle 导出，失败阻止发布；锁文件仍由既有 npm 解析流程生成，仓库内仅同步版本元数据。
- 基准：fa5b59eefa8e6d0d7e125a25711e2d3beb02fa0f；中间 SDK 未实际运行，最终安装、bundle、Windows 编译及真机测试待验证。

---

## v0.1.10 — 2026-12-12

- Expo Go 仅传 --offline，不再同时传 --host lan；专用开发版继续使用 --host lan。SDK 54 resolveHostType 明确禁止组合，offline 自动选择 LAN。
- Expo 退出时等待日志读取完成，显示实际错误及 expo.log 路径；保留 iOS Manifest 验证。
- 仅 main.rs 与版本元数据变更；UI、依赖声明、手机业务、自动更新和部署不变。
- 基准：dd3be26df67d0cf8ab9a391c47ccf0234526b298；已核对 SDK 54 官方源码，Windows 编译及真机测试待验证。

---

## v0.1.9 — 2026-12-12

- Expo Go 使用官方 --offline 参数，避免局域网测试触发在线认证；专用开发版不变。
- 显示二维码前请求本地 iOS Manifest，验证 HTTP 状态及 launchAsset.url；失败保留 Metro 并显示错误。
- 手机业务、SDK、更新模块不变；同步版本元数据。
- 基准：5da3282cc2e6a6918724c40de79d5c1fa5948a42；编译及真机验证待执行。

---

## v0.1.8 — 2026-12-12

- 默认 Expo Go 测试，保留专用开发版可选；切换模式后启动自动重启服务。
- 调用 SDK 54 UrlCreator.constructUrl({scheme:'exp'}) 与 CLI --go，开发版保留原路径；扫码提示随模式变化。
- 手机业务、依赖声明、自动更新及窗口逻辑不变。版本元数据同步。
- 基准：f3bcf10b5a36d562a8b14fea1c82f7917fa053f9；已核对 SDK 54 官方 UrlCreator 与 BundlerDevServer，Windows 编译和 iPhone 实测待验证。

---

## v0.1.7 — 2026-12-12

- 窗口按内容高度自动调整，保留原布局宽度，屏幕高度不足时保留可访问滚动；日志摘要限制两行。
- Metro /status 独立探活，使用项目安装的 SDK 54 CLI UrlCreator 生成开发链接；移除不适用的 HTTP 链接探测。
- Expo 完整输出保存 expo.log；Metro 正常但链接失败时保留服务。
- 版本元数据同步；不修改手机业务、依赖声明或更新模块。
- 基准：7b30dbb9506b8578583f5d3207c849d1056d1c20；SDK 54 源码已核对，Windows 编译与真机验证待执行。

---

## v0.1.6 — 2026-12-12

- 修复依赖锁缺失地图聚合包：在安装前使用 npm 官方 package-lock-only 解析缺失条目，再执行严格 npm ci；不修改现有依赖声明，不使用 force。
- npm stdout/stderr 持久保存至本地 npm-lock.log / npm-ci.log，失败显示错误摘要和日志路径。
- Actions 增加 Node 22、锁定文件生成及 npm ci 验证，失败阻止 EXE 发布。
- 锁文件版本元数据同步；缺失的依赖解析由 npm 在 CI 和本地执行，仓库锁文件仍需后续以验证生成的完整文件固化。
- 基准：bb123e1391e32e427ace7d7b8790115f5f27b717；实际安装与编译待 Actions 验证。

---

## v0.1.5 — 2026-12-12

- 新增 `node_runtime.rs`：检测系统及专属 Node/npm，缺失时从 nodejs.org 下载 Node 22 LTS x64 ZIP，核验官方 SHA256，解压验证并复用；仅对子进程配置 PATH。
- `main.rs`：调用统一运行环境模块，复用既有 ZIP 解压、npm 安装及 Expo 启动流程；更新模块和手机业务不变。
- `desktop/README.md` 更新运行环境说明；四处版本元数据同步 0.1.5。
- 基准：53b647ccdc4fe3e561a5978563cc6fa0ebf9a154；Windows 编译、自动部署与真机扫码待验证。

---

## v0.1.4 — 2026-12-12

- 修复桌面开发服务事件权限、监听初始化、重复启动保护、源码下载进度、npm/Expo 日志和 npm 安装超时（10分钟）、二维码接受项目 findwork scheme。
- 仅桌面启动流程和版本元数据变更；自动替换模块及手机业务代码不动。
- 基准：6747d2ed08e44db7a2fae9460bb08690dda2a28a；Windows 编译与真机测试待验证。

---

## v0.1.3 — 2026-12-12

- `desktop/src-tauri/Cargo.toml`：补充 `Win32_UI_WindowsAndMessaging` feature，修复 Actions 49004297937 的 E0432 ShellExecuteW 导入错误；版本 0.1.2 → 0.1.3（2 行替换）。
- `desktop/src-tauri/tauri.conf.json`、`package.json`、`app.json`：各仅替换一行版本号。UI、更新逻辑、手机业务源码不动。
- 验证：核对 HEAD、原始编译日志及 RAYBURST 依赖配置；Windows 编译待 Actions 验证。
- 回滚基线：`bfe785292b34ecc30e64cf53fb1c4f47b4eea744`。本次提交 SHA 与 DIFF 见 GitHub commit。

---

## v0.1.2 — 2026-12-12

**授权范围：** Windows x64 手机开发测试启动器、Expo 真二维码、GitHub Actions 编译和单文件便携更新；原有手机端业务代码不改。

- `desktop/src-tauri/src/main.rs`：新增 GitHub SourceCode 同步、Node/npm 检查、复用本项目 Expo CLI、启动/重启 Metro、读取 Expo 实际 URI 并生成二维码、检查 GitHub Releases 和 SHA256 验证。
- `desktop/src-tauri/src/portable.rs`：参照 Rayburst 既有 portable 更新模块，新增关闭旧程序→备份替换→自动启动→清理旧包，失败回滚。
- `desktop/src-tauri/Cargo.toml`、`build.rs`、`tauri.conf.json`、`icons/`：独立 Tauri 2 Windows EXE；不变更 Expo SDK 54 或移动端依赖。
- `desktop/ui/index.html`：仅版本更新、开发服务启动/重启、扫码测试二维码。
- `.github/workflows/jobwoker-windows.yml`：SourceCode 推送后 GitHub Actions 编译 Windows x64 便携 EXE，发布 GitHub Release 和 SHA256SUMS。
- `desktop/README.md`：开发环境要求、真实二维码来源、Windows 与手机连接步骤。
- `package.json`、`app.json`：仅版本 0.1.1 → 0.1.2；原有字段保持不动。

**验证：** 已读取上版 AGENTS.md、CHANGELOG.md、package.json、app.json、Expo SDK 54 文档并核对分支 HEAD；检查新文件范围与 JSON 版本同步。Windows 运行与 Expo 真机扫码需以 Actions 构建和用户设备实际测试为准，不宣称未运行的测试已通过。

**回滚基线：** `0e19e188a3d7e59118e1f7baa7905813cb9c1548`。

**提交哈希及完整 DIFF：** 以本版本 GitHub commit 页面为准（提交后生成，避免为写入自身哈希再提交）。

---

## v0.1.1 — 2026-11-02

**修改范围：** 仅开发规范和版本元数据，不涉及地图、UI 或业务逻辑。

- `AGENTS.md`：建立每次必读的唯一开发规则入口；限定授权范围、模块复用、禁止跨版本、逐版本提交与 DIFF/哈希验收。
- `CHANGELOG.md`：记录本次规则版本和修改范围。
- `package.json`、`app.json`：版本 `0.1.0` → `0.1.1`；其余字段不变。

**验证：** 核对四个目标文件的变更范围和 JSON 版本字段；未执行手机端测试（未修改业务代码）。

**回滚基线：** `2c4f3a7673c7f0f0ad4ebc4d24cc138055b88d46`

**提交哈希及完整 DIFF：** 以本版本 GitHub commit 页面为准（提交后生成，避免额外提交）。

---

## v0.1.0 — 2026-11-02

**commit:** `dba5bfe`

**改了什么:**
把用户自己写的 FindWork 项目(地图找工作 App,基于 expo-router)接入仓库,并修复之前在 Expo Go 上测试时卡顿/崩溃的根因:

- `app/(tabs)/workmap/WorkMap.tsx`:删掉手写的 O(n²) 热点圈聚合算法,换成 `react-native-map-clustering` 原生聚合;`filteredJobs`/`visibleJobs` 加 `useMemo` 缓存
- `app/(tabs)/workmap/JobMarker.tsx`:用 `React.memo` 包裹,避免父组件无关状态变化导致所有图钉重新渲染
- `package.json`:新增 `react-native-map-clustering` 依赖
- `README.md`:重写为真实的环境搭建 + 真机测试步骤

**diff 统计:** 52 个文件改动,19171 行新增(首次导入项目,体量大是正常的)

**回滚到这个版本:**
```
git checkout dba5bfe
```
