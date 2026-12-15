# ref/ —— 上游源码参考副本

本目录存放 Offline Redactor 的**上游参考源码**，由用户手动 clone，**Agent 只读不写**。

> 本目录内容已被 `.gitignore` 排除（`ref/README.md` 除外），不会提交到本仓库。

## 需要 clone 的仓库

| 目录名 | 仓库 | 用途 |
|---|---|---|
| `ref/OfficeCLI` | https://github.com/iOfficeAI/OfficeCLI | 官方 C#/.NET 实现，M0 主要研究对象 |
| `ref/Foldly` | https://github.com/RainLib/Foldly（原 RainLib/OfficeCli-rust） | Rust 文档引擎（已演进为工作台+引擎），技术参考（默认不作为核心依赖） |

```bash
git clone https://github.com/iOfficeAI/OfficeCLI ref/OfficeCLI
git clone https://github.com/RainLib/Foldly ref/Foldly
```

## 克隆后请记录快照

在 `research/UPSTREAM_SNAPSHOT.md` 中登记每个仓库的：URL、commit SHA、克隆日期、代码规模。后续所有研究结论都以该快照为准，保证可复现。

## 证据引用格式

`ref/<仓库名>/<文件路径>:<行号>`

例：`ref/OfficeCLI/src/Docx/RunMapper.cs:128`

## Foldly 范围提醒（2026-12-15）

`RainLib/OfficeCli-rust` 已改名为 `RainLib/Foldly`，现为「协作工作台 + Rust 文档引擎」13-crate Workspace（含服务端、编辑器、MCP、SDK、部署脚本）。

**M0 审计只取文档引擎 crate**：`oxml`、`office-engine`、`handler-common`、`docx-handler`、`xlsx-handler`、`pptx-handler`、`hcd-core`、`hcd-formats`、`hcd-docx`；**排除** workspace 服务端、编辑器、MCP、SDK、部署与 CLI 命令层（`officecli`）。
