# AGENTS.md — 阿悟文件脱敏工具（AWU Redactor）

离线批量文档脱敏软件（DOCX / XLSX / PPTX）。纯 Rust Workspace，自研 Rust 原生 Office 文档引擎 + 本地中文 NER（ONNX）+ egui 桌面端 + CLI，完全离线运行。产品中文名统一为「阿悟文件脱敏工具」，许可证为 MIT（见根目录 LICENSE / NOTICE）；桌面端与 CLI 共用单一 JSON 配置与 `redactor-runtime` 执行层。

## 沟通

- **始终使用简体中文回复。**

## 规格来源与优先级

1. `design.md` —— 设计对话记录，含多轮修订，**存在前后冲突时一律以文末最终结论为准**：
   - 技术路线为 **C：纯 Rust 原生移植**（不依赖外部 OfficeCLI 进程、不依赖 .NET 运行时）。
   - **M0 = OfficeCLI 源码移植审计**，是纯研究阶段，不开始正式移植。
   - 旧的 M0 定义（项目初始化 + 技术验证）已作废。
2. `docs/M2_PLAN.md` —— 当前阶段的执行计划与验收标准。
3. `docs/OOXML_MODULE_DESIGN.md` —— 在 `design.md` 基本设计思想下细化的文本映射、跨 Run 替换与写回约束。
4. `docs/M0_PLAN.md` / `docs/M1_PLAN.md` —— 已完成阶段的审计与实现记录，仅作历史依据。

## 设计同步规则

- **每一步开发前必须重新对照 `design.md` 文末最终结论及其基本设计思想**：逻辑文本与 XML 结构解耦、文本偏移映射到源节点、跨 Run 替换、格式保留、只替换修改部件、原文件永不修改。
- 当前实现若与 `design.md` 冲突，必须先修正设计偏差并更新 `docs/M2_PLAN.md`，再继续编码。
- `design.md` 前文与文末结论冲突时，以文末结论为准；细化接口可由 `docs/OOXML_MODULE_DESIGN.md` 补充，但不得改变上述基本思想。
- 每个步骤完成后同步更新阶段计划、完成项、已知限制与下一步。

## 当前阶段：M2（三个 Office Engine）

- M0 源码移植审计已完成，记录见 `docs/M0_PLAN.md`、`research/UPSTREAM_SNAPSHOT.md`。
- M1 OOXML Core 已完成，记录见 `docs/M1_PLAN.md`。
- 当前实现 `docx-engine` / `xlsx-engine` / `pptx-engine`，并接入 `text-mapping-engine` 与 `ooxml-core`。
- **当前进度**：M2 原生 OOXML 三格式引擎、DOCX revisions/numbering/glossary、XLSX/PPTX 剩余载体范围确认均已完成；M2.5 Legacy 兼容层已完成 `.doc -> .docx`、`.xls -> .xlsx`、CFB 文本提取和转换报告；M3 已实现 Regex/词典/掩码/一致性/批量管线、CLI `process/scan/doctor` 和 Espejo 本地 ONNX 推理，模型商业发行许可仍待闭合；`tests/office/` 已接入 100 份合成正常语料和 20 份边界/损坏/恶意语料回归。
- M2.5 Legacy 兼容层按 `docs/LEGACY_FORMAT_PLAN.md` 后续实施，不阻塞原生 OOXML 三格式引擎。
- 每条研究结论仍须标注证据：`ref/<仓库名>/<文件路径>:<行号>`。

## 硬性约束（不可违反）

- **完全离线**：构建与运行均不联网。禁止 HTTP 客户端、遥测、崩溃上传、自动更新检查、模型下载、在线许可证验证、MCP 服务、云端 AI、远程日志。
- **不引入外部 OfficeCLI 二进制或进程**，**不引入 .NET 运行时**。
- **不依赖联网模型或在线服务**。
- **不追求 OfficeCLI 功能/命令级对等**；只追求：支持范围内文本提取覆盖率、脱敏替换正确率、未修改 XML 部件字节保持率。
- **原文件永不修改**，结果输出到独立目录。
- **不把 `WARNING` 和 `INCOMPLETE` 混为一谈**；不支持的内容必须检测并标记 `INCOMPLETE`。
- 不复制整个 OfficeCLI；不为了兼容 OfficeCLI 命令而保留不需要的功能。

## 目录结构

当前结构（M2 实施中）：

```
.
├── AGENTS.md
├── design.md                 # 设计规格来源（以文末最终结论为准）
├── Cargo.toml / Cargo.lock
├── crates/
│   ├── ooxml-core/           # M1：ZIP/XML/Relationships/Content Types/验证/字节保持写回
│   └── text-mapping-engine/  # M2：TextOffsetMap、NodePath、跨 span 替换规划
├── docs/                     # 阶段计划与正式设计文档
├── research/                 # M0 上游快照与研究记录
└── ref/                      # 上游源码参考副本（用户手动 clone，只读，不提交）
```

后续目标结构见 `design.md` 第 4 节「修改后的仓库结构」（apps/ + crates/ + assets/ + tests/ + docs/ + packaging/）。

## ref/ 目录约定

- 由用户手动 clone 两个上游仓库到本目录，**Agent 只读不写**。
- 已列入 `.gitignore`，**不得提交到本仓库**。
- 引用证据统一格式：`ref/OfficeCLI/src/.../Foo.cs:123`。
- 上游仓库：`ref/OfficeCLI`（iOfficeAI/OfficeCLI，C#/.NET）、`ref/Foldly`（RainLib/Foldly，原 OfficeCli-rust，Rust；已演进为工作台+引擎，审计只取文档引擎 crate）。
- 克隆完成后必须在 `research/UPSTREAM_SNAPSHOT.md` 记录仓库 URL、commit SHA、克隆日期。

## 开发规则

- 使用 Cargo Workspace；提交 `Cargo.lock`。
- 依赖必须可离线构建（vendor），禁止构建期联网下载。
- 模块边界清晰；禁止巨型源文件；禁止硬编码机器相关路径。
- 每个掩码策略必须有单元测试。
- 三种 Office 格式都必须有集成测试。
- `TextOffsetMap` 必须保持逻辑文本与 XML 解耦；替换位置基于原始逻辑文本，执行时避免偏移漂移。
- 未修改 ZIP/XML 部件必须字节保持；只序列化实际修改的部件。
- 必须测试：损坏与不支持的 Office 文档、跨 Run 文本替换、原文件完整性、网络隔离。

## 里程碑顺序

M0 源码移植审计（已完成）→ M1 OOXML Core（已完成）→ M2 三个 Office Engine（已完成）→ M2.5 Legacy 兼容层（已完成）→ M3 脱敏引擎（当前）→ M4 安全与 GUI → M5 发行。

- **不跳阶段。**
- 每个里程碑结束时：跑全部相关测试 → 更新文档 → 报告完成项 → 报告已知限制 → 明确下一里程碑。
- **不得把未完成的功能静默标记为已完成。**

## 交接

- 本次 M2 任务交接文档：`docs/HANDOVER.md`。
- 接手者必须先阅读 `docs/HANDOVER.md`、`AGENTS.md`、`design.md`、`docs/M2_PLAN.md`。

## 正式交付文档（不是普通说明）

`SECURITY.md`、`OOXML_SUPPORT.md`、`MODEL_LICENSES.md` 属于正式交付物，需说明：哪些数据被处理、哪些没被处理、是否发生过网络通信。

## 常用命令

```bash
git status
cargo test --offline
cargo fmt --check
cargo clippy --offline --all-targets
```
