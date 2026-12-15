# UPSTREAM_SNAPSHOT —— 上游源码快照（M0 / T1）

> 登记日期：2026-12-15（克隆当日）｜状态：**T1 已完成**
> 约定：`ref/` 下源码只读，不提交；后续所有研究结论以本快照为准（可复现）。

## 1. 仓库快照

| 项 | ref/OfficeCLI | ref/Foldly |
|---|---|---|
| 仓库 URL | https://github.com/iOfficeAI/OfficeCLI | https://github.com/RainLib/Foldly |
| 历史名称 | — | 原 `RainLib/OfficeCli-rust`（已改名） |
| 本地路径 | `ref/OfficeCLI` | `ref/Foldly` |
| commit SHA | `b7f745c47e596795ca699e083dc23a43eed23c88` | `c4d062c62d353caf3574287b0c74968825a7d5d4` |
| 最近提交 | `b7f745c` 2026-12-15 `chore(release): bump version to 1.0.165` | `c4d062c` 2026-12-09 `Merge pull request #121 from RainLib/feature/docx-bookmark-best-effort` |
| 语言 / 运行时 | C# / .NET 10，单文件自包含发布 | Rust 2021（`ref/Foldly/Cargo.toml` workspace） |
| 代码规模 | 371 个 `.cs` 文件 / 约 284,083 行（不含 bin/obj） | 303 个 `.rs` 文件 / 约 266,769 行（`crates/` 下 13 个 crate） |
| 许可证文件 | `LICENSE`、`NOTICE`、`THIRD-PARTY-NOTICES.txt` | `LICENSE`（Apache-2.0）、`Cargo.toml` 声明 `license = "Apache-2.0"`（`ref/Foldly/Cargo.toml:22`） |
| 锁文件 | —（NuGet / .NET 发布） | **无 `Cargo.lock`**（上游未提交；我方必须自行 vendor 并提交 lock） |

## 2. Foldly 形态变化（影响 T3 审计范围）

`RainLib/OfficeCli-rust` → `RainLib/Foldly` 后，项目从「纯 Rust Office CLI」演进为「协作工作台 + Rust 文档引擎」：

- Workspace 13 个 crate（`ref/Foldly/Cargo.toml:3-16`）：`canvas-core`、`officecli`、`office-engine`、`oxml`、`hcd-core`、`hcd-docx`、`hcd-formats`、`docx-handler`、`xlsx-handler`、`pptx-handler`、`pdf-handler`、`handler-common`、`template-merger`。
- 同时含 workspace 服务端、编辑器（TS/TSX）、MCP、SDK、部署脚本（`deploy/`、`docker-compose.yaml`）。

**T3 审计只取文档引擎 crate**，排除服务端 / 编辑器 / MCP / SDK / 部署 / `officecli` 命令层。

## 3. 各 crate 规模基线（T1 统计，行数为 `.rs` 总行）

| crate | 文件 | 行数 | M0 相关性 |
|---|---|---|---|
| `oxml` | 10 | 3,353 | 核心（OOXML 包/XML） |
| `office-engine` | 11 | 7,861 | 核心（统一文档接口） |
| `handler-common` | 18 | 2,292 | 核心（`TextOffsetMap`、find/replace） |
| `docx-handler` | 14 | 27,966 | 核心（Word，跨 Run 映射重点） |
| `xlsx-handler` | 28 | 19,644 | 核心（Excel，SharedStrings 重点） |
| `pptx-handler` | 14 | 16,202 | 核心（PPT，Shape 文本定位重点） |
| `hcd-core` | 48 | 41,077 | 待评估（通用格式库） |
| `hcd-formats` | 31 | 55,815 | 待评估（通用格式库） |
| `hcd-docx` | 12 | 15,246 | 待评估 |
| `officecli` | 89 | 59,412 | 不移植（CLI/MCP/批处理层） |
| `pdf-handler` | 15 | 13,182 | 不移植（V1 不做 PDF） |
| `canvas-core` | 12 | 4,548 | 不移植（画布/白板） |
| `template-merger` | 1 | 171 | 不移植 |

## 4. OfficeCLI（C#）结构基线

- 入口与命令层：`ref/OfficeCLI/src/officecli/`（`CommandBuilder.*.cs`、`Program.cs`、`McpServer.cs`）。
- 核心：`Core/` 163 个 `.cs`（含 `Chart/`、`Diagram/`、`Formula/`、`Markdown/`、`Rendering/`、`TableStyles/`、`Watch/`）。
- 格式处理器：`Handlers/` 176 个 `.cs`，分 `Word/`、`Excel/`、`Pptx/`、`Rendering/`。
- 其他：`plugins/`、`sdk/`、`npm/`、`schemas/`、`skills/`。

## 5. 许可证初步观察（详见 `docs/LICENSE_AUDIT.md`）

- 两仓库均声明 Apache-2.0。
- OfficeCLI 另有 `NOTICE` 与 `THIRD-PARTY-NOTICES.txt`，T6 必须逐条核对（Apache-2.0 的 NOTICE 义务）。
- Foldly 仅见 `LICENSE` + `Cargo.toml` 声明；需检查是否含 NOTICE、第三方依赖许可证清单（`cargo-license` / `cargo-deny` 口径）。
- **两仓库的第三方依赖许可证尚未审计**，属 T6 未完成项。

## 6. T1 未完成项 / 备注

- [x] 两仓库 URL / SHA / 日期 / 规模登记
- [ ] 上游最小 demo 跑通（需离线构建验证；上游无 `Cargo.lock`，直接 `cargo build` 会联网拉依赖，**禁止在本项目构建约束下执行**，改用源码静态分析）
- [ ] 第三方依赖许可证清单（T6）
- [ ] 每文件来源登记模板（T6，随 `docs/LICENSE_AUDIT.md` 交付）
