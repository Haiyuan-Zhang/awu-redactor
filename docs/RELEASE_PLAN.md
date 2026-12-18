# 阿悟文件脱敏工具 —— 桌面端与发行交付记录

> 状态：**GUI/CLI 单一配置与一致性已完成；四平台打包与 GitHub Actions 发布已验证成功（v0.1.0 Release 已产出 6 个安装包 + SHA256SUMS）；夸克网盘上传与永久目录分享链接已跑通（`https://pan.quark.cn/s/9a69265c4168`，远端目录 `/阿悟文件脱敏工具`）；官网产品页已部署上线（https://www.awooa.com/works/awu-redactor/，2026-12-18 核验通过）。**

## 已完成

### 1. 产品命名与许可证

- 软件中文名统一为 **阿悟文件脱敏工具**（AWU Redactor），CLI `--help`、GUI 窗口标题、安装包与 README 均已更新。
- 许可证切换为 **MIT**：新增根目录 `LICENSE`；`Cargo.toml` 的 `license = "MIT"`；新增 `NOTICE` 记录上游 Apache-2.0 参考项目与发布期使用的第三方 kuake CLI（独立进程、不随软件分发）。
- 上游参考仍为「参考后重写/自研」，未复制上游源码；`docs/LICENSE_AUDIT.md` 的逐文件登记规则不变。

### 2. 单一配置文件与共享执行层

- `redactor-config` 新增 `AppConfig`：单一 JSON 同时包含 `policies`、`dictionary`、`consistent_batch`、`model_dir`；默认配置 `assets/config/default.json` 通过 `include_str!` 内嵌，安装后可脱离源码目录运行。
- 新增 `crates/redactor-runtime`：`load_settings` / `collect_inputs` / `run_batch` / `cli_exit_ok`。GUI 与 CLI 只做展示，实际处理全部走这里。
- CLI 二进制改名 `awu-redactor`，新增全局 `--config <FILE>`，保留 `--policy` / `--dictionary` / `--consistent-batch` 兼容覆盖。
- 一致性测试：`apps/redactor-cli/tests/consistency.rs` 验证同配置下 CLI 输出与共享运行时输出逐字节一致；`crates/redactor-runtime/tests/runtime.rs` 覆盖相对模型路径解析、输入收集、无模型 INCOMPLETE 状态。

### 3. 图形界面

- 新增 `apps/redactor-gui`（eframe/egui 0.35，glow 后端，`rfd` 文件对话框），二进制 `awu-redactor-gui`，窗口标题与界面均为「阿悟文件脱敏工具」。
- 界面功能：选择/恢复配置文件、输入文件或目录、输出目录、后台线程执行、逐文件状态与替换数量/未完成原因展示、汇总统计。
- 自动加载系统 CJK 字体（macOS STHeiti、Windows 微软雅黑/黑体），无打包字体下载。
- 本地已在 macOS arm64 编译、启动并截屏确认中文界面渲染正常。

### 4. 打包与发布

- `scripts/package-macos.sh <version> <arm64|x64> [target-triple]`：生成 `阿悟文件脱敏工具.app`（含 GUI 与 CLI 两个可执行文件、Info.plist、LICENSE/NOTICE）并 ad-hoc 签名，输出 `.dmg`（含 Applications 快捷方式与使用说明）。
- `packaging/windows/installer.nsi`（UTF-8 BOM）+ `packaging/windows/package.ps1`：NSIS 当前用户安装包（`*-setup.exe`）与便携 zip；`makensis` 缺失时直接失败，`SRC_DIR` 传入绝对路径，便携包说明文件命名为 `README.txt` 避免跨平台解压编码问题。
- `.github/workflows/release.yml`：
  - `test`：工作区测试（排除 GUI 二进制）。
  - `build-macos`：单 `macos-15` runner 交叉编译 arm64/x64 并调用打包脚本，上传 `macos-arm64` / `macos-x64` artifact。
  - `build-windows`：matrix（`windows-latest` x64、`windows-11-arm` arm64）编译并暂存二进制。
  - `package-windows`：`choco install nsis` 后运行 `package.ps1`，上传 `windows-packages`。
  - `release`：汇总产物生成 `SHA256SUMS.txt`，创建/更新 GitHub Release。
  - `quark-upload`：仅当配置 `KUAKE_COOKIE` Secret 时执行，下载 kuake CLI 并调用 `scripts/publish-quark.sh`；未配置时在工作流摘要中给出提示。
- `scripts/publish-quark.sh`：上传安装包与 `LATEST_VERSION.txt` 到 `/阿悟文件脱敏工具`，未指定 `QUARK_SHARE_URL` 时调用 `kuake share` 生成永久分享链接并写入 `dist/quark-share-link.txt`。
- `scripts/quark-ci-publish.sh`：一键写入 `KUAKE_COOKIE` Secret（stdin 管道，不回显）、触发工作流、轮询等待、从日志提取分享链接并写入仓库 Variable `QUARK_SHARE_URL`，可选回填官网产品页占位符。

### 5. 首次 Actions 验证结果

- 工作流运行 `49818548178`（提交 `5707083`）全部 job 成功：`test`、`build-macos`、`build-windows (x64/arm64)`、`package-windows`、`release`；`quark-upload` 因未配置 Secret 仅执行提示步骤。
- GitHub Release `v0.1.0` 产物：
  - `AwuRedactor-0.1.0-macos-arm64.dmg`（9.8 MB）
  - `AwuRedactor-0.1.0-macos-x64.dmg`（10.8 MB）
  - `AwuRedactor-0.1.0-windows-x64-setup.exe`（5.9 MB）
  - `AwuRedactor-0.1.0-windows-x64-portable.zip`（8.7 MB）
  - `AwuRedactor-0.1.0-windows-arm64-setup.exe`（5.1 MB）
  - `AwuRedactor-0.1.0-windows-arm64-portable.zip`（8.2 MB）
  - `SHA256SUMS.txt`

### 6. 官网（仅本地仓库）

- `~/vmshare/awooa/awooaWebnSpaSvr` 新增 `works/awu-redactor/index.html`，并在首页作品橱窗与 `works/index.html` 增加入口；未触碰未提交的 OffiX 改动，未部署到线上（用户明确要求）。
- 页面主下载按钮已回填夸克网盘永久目录链接 `https://pan.quark.cn/s/9a69265c4168`，产品名同步改为「阿悟文件脱敏工具」。

### 7. 夸克网盘发布记录

- 已配置 GitHub Secret `KUAKE_COOKIE`（由用户在本机通过 `scripts/set-quark-cookie.sh` 从文本文件提取后写入）；仓库 Variable `QUARK_SHARE_URL=https://pan.quark.cn/s/9a69265c4168`。
- 工作流 `50095562962` 全部成功：安装包、`LATEST_VERSION.txt`、`SHA256SUMS.txt` 上传到夸克网盘 `/阿悟文件脱敏工具`，并生成永久目录分享链接。
- 修复了 `scripts/publish-quark.sh` 在 `dist` 工作目录下写链接文件路径错误的问题，并在上传后输出远端目录清单用于核对。
- 旧命名目录 `/阿悟脱敏` 及旧分享链接 `https://pan.quark.cn/s/4162c890a0c4` 仍保留在网盘中，可手动删除。

## 已知限制 / 待办

- **夸克凭证有效期**：`KUAKE_COOKIE` 为浏览器登录 Cookie，过期后上传步骤会失败，需要重新获取并更新 Secret。
- **模型未捆绑**：本地 NER 模型许可证未闭合，安装包不含模型；无模型时结果如实标记 `INCOMPLETE`。
- **安装包未签名/未公证**：macOS 依赖 ad-hoc 签名，Windows 无代码签名，首次运行可能触发系统提示。
- 官网已部署：2026-12-18 上传 `index.html`、`works/index.html`、`works/awu-redactor/index.html` 到生产机 `/opt/www`（部署前备份 `/home/awooa/www-backup-20261218-rename.tgz`），线上核验新名称、夸克链接与 200 状态均正常，线上文件与本地逐字节一致。
