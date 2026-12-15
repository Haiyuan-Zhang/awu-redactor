# AGENTS.md — Offline Redactor

离线批量文档脱敏软件（DOCX / XLSX / PPTX）。纯 Rust Workspace，自研 Rust 原生 Office 文档引擎 + 本地中文 NER（ONNX）+ egui 桌面端 + CLI，完全离线运行。

## 沟通

- **始终使用简体中文回复。**

## 规格来源与优先级

1. `design.md` —— 设计对话记录，含多轮修订，**存在前后冲突时一律以文末最终结论为准**：
   - 技术路线为 **C：纯 Rust 原生移植**（不依赖外部 OfficeCLI 进程、不依赖 .NET 运行时）。
   - **M0 = OfficeCLI 源码移植审计**，是纯研究阶段，不开始正式移植。
   - 旧的 M0 定义（项目初始化 + 技术验证）已作废。
2. `docs/M0_PLAN.md` —— 当前阶段的执行计划与验收标准。

## 当前阶段：M0（源码移植审计）

- **只做研究，不写正式引擎代码。**
- 允许的工程动作仅限：建 `docs/`、`research/` 目录，写研究文档，记录上游 commit SHA。
- 交付 6 份文档（见 `docs/M0_PLAN.md`）+ `research/UPSTREAM_SNAPSHOT.md`。
- 一次性验证代码（spike）必须放 `spikes/`，不进 `crates/`，且**需用户批准后**才能写。
- 每条研究结论必须标注证据：`ref/<仓库名>/<文件路径>:<行号>`。

## 硬性约束（不可违反）

- **完全离线**：构建与运行均不联网。禁止 HTTP 客户端、遥测、崩溃上传、自动更新检查、模型下载、在线许可证验证、MCP 服务、云端 AI、远程日志。
- **不引入外部 OfficeCLI 二进制或进程**，**不引入 .NET 运行时**。
- **不依赖联网模型或在线服务**。
- **不追求 OfficeCLI 功能/命令级对等**；只追求：支持范围内文本提取覆盖率、脱敏替换正确率、未修改 XML 部件字节保持率。
- **原文件永不修改**，结果输出到独立目录。
- **不把 `WARNING` 和 `INCOMPLETE` 混为一谈**；不支持的内容必须检测并标记 `INCOMPLETE`。
- 不复制整个 OfficeCLI；不为了兼容 OfficeCLI 命令而保留不需要的功能。

## 目录结构

M0 阶段（当前）：

```
.
├── AGENTS.md
├── design.md                 # 设计对话记录（规格来源，以文末结论为准）
├── docs/                     # M0 交付文档
├── research/                 # 上游快照与研究笔记
└── ref/                      # 上游源码参考副本（用户手动 clone，只读，不提交）
```

M1 之后的目标结构见 `design.md` 第 4 节「修改后的仓库结构」（apps/ + crates/ + assets/ + tests/ + docs/ + packaging/）。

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
- 必须测试：损坏与不支持的 Office 文档、跨 Run 文本替换、原文件完整性、网络隔离。

## 里程碑顺序

M0 源码移植审计 → M1 OOXML Core → M2 三个 Office Engine → M3 脱敏引擎 → M4 安全与 GUI → M5 发行。

- **不跳阶段。**
- 每个里程碑结束时：跑全部相关测试 → 更新文档 → 报告完成项 → 报告已知限制 → 明确下一里程碑。
- **不得把未完成的功能静默标记为已完成。**

## 正式交付文档（不是普通说明）

`SECURITY.md`、`OOXML_SUPPORT.md`、`MODEL_LICENSES.md` 属于正式交付物，需说明：哪些数据被处理、哪些没被处理、是否发生过网络通信。

## 常用命令

```bash
git status
cargo test --offline
cargo fmt --check
cargo clippy --offline --all-targets
```
