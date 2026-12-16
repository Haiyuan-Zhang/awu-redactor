# 阿悟脱敏 —— 桌面端与发行交付记录

> 状态：**GUI/CLI 单一配置与一致性已完成；四平台打包与 GitHub Actions 发布已接入；夸克网盘上传待配置 `KUAKE_COOKIE` Secret；官网产品页仅本地修改、按用户要求暂不部署。**

## 已完成

### 1. 产品命名与许可证

- 软件中文名统一为 **阿悟脱敏**（AWU Redactor），CLI `--help`、GUI 窗口标题、安装包与 README 均已更新。
- 许可证切换为 **MIT**：新增根目录 `LICENSE`；`Cargo.toml` 的 `license = "MIT"`；新增 `NOTICE` 记录上游 Apache-2.0 参考项目与发布期使用的第三方 kuake CLI（独立进程、不随软件分发）。
- 上游参考仍为「参考后重写/自研」，未复制上游源码；`docs/LICENSE_AUDIT.md` 的逐文件登记规则不变。

### 2. 单一配置文件与共享执行层

- `redactor-config` 新增 `AppConfig`：单一 JSON 同时包含 `policies`、`dictionary`、`consistent_batch`、`model_dir`；默认配置 `assets/config/default.json` 通过 `include_str!` 内嵌，安装后可脱离源码目录运行。
- 新增 `crates/redactor-runtime`：`load_settings` / `collect_inputs` / `run_batch` / `cli_exit_ok`。GUI 与 CLI 只做展示，实际处理全部走这里。
- CLI 二进制改名 `awu-redactor`，新增全局 `--config <FILE>`，保留 `--policy` / `--dictionary` / `--consistent-batch` 兼容覆盖。
- 一致性测试：`apps/redactor-cli/tests/consistency.rs` 验证同配置下 CLI 输出与共享运行时输出逐字节一致；`crates/redactor-runtime/tests/runtime.rs` 覆盖相对模型路径解析、输入收集、无模型 INCOMPLETE 状态。

### 3. 图形界面

- 新增 `apps/redactor-gui`（eframe/egui 0.35，glow 后端，`rfd` 文件对话框），二进制 `awu-redactor-gui`，窗口标题与界面均为「阿悟脱敏」。
- 界面功能：选择/恢复配置文件、输入文件或目录、输出目录、后台线程执行、逐文件状态与替换数量/未完成原因展示、汇总统计。
- 自动加载系统 CJK 字体（macOS STHeiti、Windows 微软雅黑/黑体），无打包字体下载。
- 本地已在 macOS arm64 编译、启动并截屏确认中文界面渲染正常。

### 4. 打包与发布

- `scripts/package-macos.sh <version> <arm64|x64>`：生成 `阿悟脱敏.app`（含 GUI 与 CLI 两个可执行文件、Info.plist、LICENSE/NOTICE）并 ad-hoc 签名，输出 `.dmg`（含 Applications 快捷方式与使用说明）。
- `packaging/windows/installer.nsi` + `packaging/windows/package.ps1`：NSIS 当前用户安装包（`*-setup.exe`）与便携 zip。
- `.github/workflows/release.yml`：测试 → macOS arm64/x64（`macos-15` / `macos-15-intel`）→ Windows x64/arm64（`windows-latest` / `windows-11-arm`）→ Windows 打包 → GitHub Release（含 SHA256SUMS）→ 夸克网盘上传（条件：配置 `KUAKE_COOKIE` Secret；可选 `QUARK_SHARE_URL` Variable 复用永久目录链接）。
- `scripts/publish-quark.sh`：上传安装包与版本标记到 `/阿悟脱敏`，未指定 `QUARK_SHARE_URL` 时调用 `kuake share` 生成永久分享链接并写入运行摘要。

### 5. 官网（仅本地仓库）

- `~/vmshare/awooa/awooaWebnSpaSvr` 新增 `works/awu-redactor/index.html`，并在首页作品橱窗与 `works/index.html` 增加入口；未触碰未提交的 OffiX 改动，未部署到线上（用户明确要求）。
- 页面主下载按钮指向夸克网盘目录链接（链接在首次配置凭证上传后回填）。

## 已知限制 / 待办

- **夸克凭证**：本机 Quark 浏览器 Cookie 库（`~/Library/Application Support/Quark/Default/Cookies`）中仅发现 `pan.quark.cn` 的 `ctoken`，没有 kuake 需要的 `__pus` / `__puus`，无法自动提取。需用户在已登录的浏览器中打开 `pan.quark.cn` 后，从开发者工具请求头复制 Cookie，通过终端私密输入写入 GitHub Secret `KUAKE_COOKIE`。
- **模型未捆绑**：本地 NER 模型许可证未闭合，安装包不含模型；无模型时结果如实标记 `INCOMPLETE`。
- **安装包未签名/未公证**：macOS 依赖 ad-hoc 签名，Windows 无代码签名，首次运行可能触发系统提示。
- **Windows 构建未本地验证**：arm64 runner 标签 `windows-11-arm` 与 NSIS 打包需由首次 Actions 运行确认。
- 官网页面下载链接回填与部署留待夸克链接生成后按用户安排处理。
