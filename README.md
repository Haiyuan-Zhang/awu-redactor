# 阿悟文件脱敏工具（AWU Redactor）

> 完全离线、本地处理的 Office 文档批量脱敏工具 —— 图形界面与命令行共用同一份配置文件、同一套脱敏内核，同一配置下输出结果逐字节一致。

- 出品：成都悟啊科技有限公司（阿悟工坊 / AWOOA）
- 许可证：[MIT](LICENSE)
- 官网产品页：https://www.awooa.com/works/awu-redactor/

## 特性

- **完全离线**：运行时没有任何 HTTP 客户端、遥测、自动更新、模型下载或云端调用。
- **两种前端，一个内核**：桌面端（egui）与命令行（`awu-redactor`）都只负责展示，实际处理统一调用 `redactor-runtime`。
- **单一配置文件**：GUI 和 CLI 读取同一份 JSON 规则文件（`--config rules.json`），也可以直接使用内嵌默认配置。
- **格式覆盖**：DOCX / XLSX / PPTX；`.doc` / `.xls` 先升级为 OOXML 再脱敏。
- **原文件永不修改**：结果写入独立输出目录；目标文件已存在时拒绝覆盖。
- **格式保持**：未修改的 ZIP/XML 部件按原始字节写回，仅序列化实际修改的部件。
- **状态如实报告**：`PASS` / `WARNING` / `INCOMPLETE` / `ERROR` 严格区分，未覆盖内容绝不冒充成功。
- **识别能力**：正则（手机号、身份证、银行卡、统一社会信用代码、邮箱、固话）、用户词典、可选本地 ONNX NER，以及正文、表格、页眉页脚、批注、备注等载体。

## 下载与安装

安装包通过 GitHub Actions 自动构建：

| 平台 | 架构 | 产物 |
|---|---|---|
| macOS | Apple Silicon (arm64) | `AwuRedactor-<版本>-macos-arm64.dmg` |
| macOS | Intel (x64) | `AwuRedactor-<版本>-macos-x64.dmg` |
| Windows | x64 | `AwuRedactor-<版本>-windows-x64-setup.exe`、`...-portable.zip` |
| Windows | arm64 | `AwuRedactor-<版本>-windows-arm64-setup.exe`、`...-portable.zip` |

- GitHub Releases：https://github.com/Haiyuan-Zhang/awu-redactor/releases
- 夸克网盘最新安装包目录（永久分享链接）：https://pan.quark.cn/s/9a69265c4168 （Release 工作流上传后写入仓库 Variable `QUARK_SHARE_URL` 复用同一链接）

> 安装包未做 Apple Developer ID 公证与 Windows 代码签名，首次打开请按包内「使用说明」放行。

## 图形界面

启动「阿悟文件脱敏工具」后：

1. 选择配置文件（或使用内嵌默认配置）；
2. 选择待处理的文件/目录与输出目录；
3. 点击「开始脱敏」，查看每个文件的状态、替换数量与未完成原因。

界面与命令行一样，不会修改原文件，也不会发起任何网络请求。

## 命令行

```bash
awu-redactor --help
awu-redactor doctor
awu-redactor --config rules.json process ./待处理 --output ./脱敏结果 --allow-incomplete
awu-redactor --config rules.json scan ./待处理        # 输出到临时目录，不改原文件
```

macOS 安装包内的命令行路径：`/Applications/阿悟文件脱敏工具.app/Contents/MacOS/awu-redactor`。

### 状态与退出码

- `PASS` / `WARNING`：退出码 0。
- `INCOMPLETE` / `ERROR`：退出码 1；显式传入 `--allow-incomplete` 时 `INCOMPLETE` 返回 0。
- 未配置本地 NER 模型、或文档含有暂不支持的载体（文本框、图表、SmartArt 等）时，结果会如实标记 `INCOMPLETE`。
- 当前仓库不捆绑 NER 模型（候选模型许可证尚未闭合）；模型到位后可通过配置里的 `model_dir` 或 `--model-dir` 指定。

## 配置文件（GUI 与 CLI 共用）

默认配置见 [assets/config/default.json](assets/config/default.json)，也是二进制内嵌的默认规则。

```json
{
  "version": 1,
  "policies": {
    "person": { "enabled": true, "strategy": "initials", "keep_prefix": 1, "keep_suffix": 0, "preserve_suffix": [] },
    "phone": { "enabled": true, "strategy": "preserve_ends", "keep_prefix": 3, "keep_suffix": 4, "preserve_suffix": [] },
    "id_card": { "enabled": true, "strategy": "preserve_ends", "keep_prefix": 3, "keep_suffix": 4, "preserve_suffix": [] },
    "company": { "enabled": true, "strategy": "initials_and_suffix", "keep_prefix": 1, "keep_suffix": 0, "preserve_suffix": ["有限公司", "股份有限公司", "集团"] },
    "organization": { "enabled": true, "strategy": "initials_and_suffix", "keep_prefix": 1, "keep_suffix": 0, "preserve_suffix": ["银行", "公司", "中心", "大学"] }
  },
  "dictionary": {
    "version": 1,
    "entries": [
      { "text": "中国人民银行", "entity_type": "organization" },
      { "text": "中国建设银行股份有限公司", "entity_type": "company" }
    ]
  },
  "consistent_batch": false,
  "model_dir": null
}
```

- `policies`：实体类型 → 掩码策略（`preserve_ends` / `initials` / `initials_and_suffix` / `wildcard` / `hierarchical_address` / `dictionary_mapping`）。
- `dictionary`：用户词典条目。
- `consistent_batch`：同一批次内相同实体使用一致掩码。
- `model_dir`：可选本地 NER 模型目录；相对路径相对于配置文件所在目录解析。
- 命令行保留 `--policy` / `--dictionary` / `--consistent-batch` 作为旧参数兼容覆盖。使用同一份配置文件时，GUI 与 CLI 的脱敏输出逐字节一致（有集成测试 `apps/redactor-cli/tests/consistency.rs` 校验）。

## 从源码构建与测试

```bash
cargo test --offline --workspace
cargo clippy --offline --all-targets
cargo fmt --check
cargo build --offline --release -p redactor-cli -p redactor-gui
```

本地打包（macOS）：

```bash
bash scripts/package-macos.sh 0.1.0 arm64
```

## 发布与夸克网盘

`.github/workflows/release.yml` 会在推送 `v*` 标签或手动触发时：

1. 运行工作区测试；
2. 在 macOS 与 Windows 的 Intel/ARM 四个平台构建 GUI + CLI；
3. 生成 macOS `.dmg`、Windows NSIS 安装包与便携 zip，发布到 GitHub Release；
4. 若配置了仓库 Secret `KUAKE_COOKIE`，通过 `kuake` CLI 上传最新安装包到夸克网盘 `/阿悟文件脱敏工具` 并生成/复用永久目录分享链接；把生成的链接写入仓库 Variable `QUARK_SHARE_URL` 后，后续发布复用同一链接。

### 获取夸克 Cookie 并完成上传

`kuake` 需要夸克网盘网页登录态中的 `__pus` 与 `__puus` Cookie：

1. 在已登录的浏览器中打开 <https://pan.quark.cn/>（推荐用已登录的夸克浏览器；若开发者工具不可用，可用 Chrome/Edge 登录同一账号）；
2. 打开开发者工具（macOS `⌥⌘I`，Windows `F12`）→ Network（网络）面板 → 刷新页面；
3. 点击任意一条发往 `pan.quark.cn` 的请求，在 Request Headers 中复制整行 `Cookie:` 的值（应包含 `__pus=` 和 `__puus=`）；
4. 把整行 Cookie 文本保存到 `~/quark-cookie.txt`（不要发到聊天、Issue 或写进仓库文件）；
5. 运行脚本：从文件提取 Cookie 后清空并删除该文件，再写入 GitHub Secret → 触发工作流 → 等待上传并提取永久目录分享链接 → 写回仓库 Variable `QUARK_SHARE_URL` → 回填官网产品页链接：

```bash
bash scripts/set-quark-cookie.sh
# 或指定文件路径：bash scripts/set-quark-cookie.sh ~/Desktop/cookie.txt
# 只校验能否提取、不提交：bash scripts/set-quark-cookie.sh ~/quark-cookie.txt --dry-run
```

> 脚本把 Cookie 通过 stdin 交给 `gh secret set`，不会打印到终端；读取成功后删除本地 Cookie 文件。也可直接以 `KUAKE_COOKIE` 环境变量运行 `scripts/quark-ci-publish.sh`。

## 已知限制

- 本地 NER 模型许可证尚未闭合，暂不随安装包分发；无模型时结果标记 `INCOMPLETE`。
- 文本框、SmartArt、域代码、图表、动画等载体检测为 `INCOMPLETE`，详见 `docs/HANDOVER.md` 与 `docs/M3_PLAN.md`。
- 安装包未做商业代码签名与 Apple 公证。

## 许可证

本项目采用 [MIT License](LICENSE)。上游参考与第三方工具声明见 [NOTICE](NOTICE)。
