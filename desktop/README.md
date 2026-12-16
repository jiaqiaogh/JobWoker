# YourWork Windows 手机测试启动器

- 源码版本：v0.1.5，分支：SourceCode。
- Windows x64 单文件 EXE（运行时依赖系统 WebView2）。
- 电脑需要访问 GitHub/npm/nodejs.org；启动器优先使用现有兼容 Node.js/npm，否则自动部署官方 Node 22 LTS x64 到 `%LOCALAPPDATA%/JobWoker/runtime/node`，校验 SHA256 并复用，不修改系统 PATH；第一次启动开发服务时，启动器自动从当前 SourceCode HEAD 下载手机源码，并运行 `npm ci`。
- 启动器执行原项目 Expo SDK 54 的 `node_modules/expo/bin/cli start --dev-client --host lan --port 8081`。
- 使用 Expo 官方服务器的 `/_expo/open?platform=ios&runtime=custom` 获取实际手机开发客户端 URI；如果当前 Expo SDK 不支持该端点，则通过旧版 `/_expo/link` 响应的 Location 获取真实链接。不猜测二维码地址。
- 需要在手机上预先安装此项目专属 Expo development build。手机与电脑连接同一个可互访的局域网，Windows 防火墙允许 Node.js 入站连接。
- GitHub Actions 在 SourceCode 更新时生成 `YourWork_<version>_x64.exe`，上传 GitHub Release 和 Actions Artifacts。
- 更新机制：GitHub Release 检查更高版本 → 核验 GitHub 资产 SHA256 → 缓存到临时子目录 → 启动同一 EXE 的 `--replace-portable` 模式 → 退出旧进程 → 原文件备份替换 → 启动新程序 → 清理备份和临时文件。沿用 RAYBURST 的便携更新结构。
- 本版本只新增桌面启动器，不修改 `app/`、`components/`、`hooks/` 中任意文件。更新软件前需用户确认。
- 本启动器仅提供手机开发服务，不提供桌面地图预览、手机原生 APK/IPA 构建或生产版本的 OTA 更新。
