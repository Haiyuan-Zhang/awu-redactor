# OFFICE_ENGINE_PORTING_PLAN —— 移植总计划（M0 / T8 主文档）

> 状态：**初稿（2026-12-15）**｜证据格式：`ref/<仓库>/<路径>:<行号>`
> 本文档是 M0 的汇总交付物：模块判定表（移植 / 参考后重写 / 自研）、工作量、风险、M0 出口决策、M1 衔接。

---

## 1. 背景与结论

**技术路线 C（纯 Rust 原生移植）可行。** 依据：
- Foldly 已用纯 Rust 实现三格式 handler + `TextOffsetMap` + find/replace（`ref/Foldly/crates/`），证明路线成立；
- 但 Foldly 已演进为「工作台 + 引擎」（13 crate，含服务端/编辑器/MCP），**不应作为依赖**；
- OfficeCLI（C#）提供架构与写回策略参考，**不复制代码**（无 .NET）。

**最终策略：参考后重写为主，自研为辅，不直接移植。**

---

## 2. 模块判定表（核心交付）

| 模块 | 上游来源 | 判定 | 理由 | 工作量 |
|---|---|---|---|---|
| `ooxml-core`（ZIP/XML/Relationship/ContentTypes/部件注册） | Foldly `oxml`（3,353 行） | **参考后重写** | raw copy 写回模式成熟（`archive.rs:173,270-271`）；但含我方不需要的 chart_preview 等 | 5–8 人日 |
| `text-mapping-engine`（TextOffsetMap/NodePath/替换） | Foldly `handler-common`（2,292 行） | **参考后重新设计** | 上游用 char 偏移、span 有重复计数缺陷（`text_offset.rs:29,42`）；我方改字节偏移+分区 span | 5–7 人日 |
| `docx-engine` | Foldly `docx-handler`（27,966 行） | **参考后裁剪重写** | 跨 Run/paraId 重锚实践（`text_offset.rs:25-28`）；裁掉模板/书签等非脱敏能力 | 8–12 人日 |
| `xlsx-engine` | Foldly `xlsx-handler`（19,644 行） | **参考后裁剪重写** | SharedStrings 与 cell 定位（`text_offset.rs:22-45`）；不重算公式 | 6–10 人日 |
| `pptx-engine` | Foldly `pptx-handler`（16,202 行） | **参考后裁剪重写** | Shape/run 定位（`text_offset.rs:26-43`）；修掉重复 span 缺陷，补 run 粒度 | 6–10 人日 |
| `office-engine`（统一接口） | Foldly `handler-common::DocumentHandler` + OfficeCLI `IDocumentHandler.cs:65-78` | **参考后自研** | 三层架构（view/query/raw）借鉴；trait 形态照需求收敛 | 2–3 人日 |
| XML 路径解析（NodePath） | OfficeCLI `PathIndex.cs:21-27` | **自研** | 1-based 路径+下标转换思路可用；不引 XPath（`RUST_DEPENDENCY_PLAN.md` §3） | 1–2 人日 |
| 掩码/一致性映射引擎 | design.md 第 4 节 | **自研** | 上游无对应能力 | 5–8 人日 |
| 识别引擎（regex/词典） | — | **自研** | 上游无对应能力 | 4–6 人日 |
| 批量 Pipeline + CLI | Foldly `officecli`（59,412 行） | **自研（极简）** | 不移植 CLI/MCP/Resident；只做脱敏子集 | 3–5 人日 |
| Office 渲染（HTML/SVG/PNG） | OfficeCLI `Core/Rendering/`、Foldly `canvas-core` | **不实现** | 脱敏不依赖渲染 | 0 |
| Excel 公式计算 | OfficeCLI `Core/Formula/` | **不实现** | 首版只保证公式不被误改 | 0 |
| MCP / Agent / Skill | 双上游均有 | **不实现（禁止）** | 与完全离线冲突（`AGENTS.md` 硬性约束） | 0 |
| PDF / 旧格式 / 画布 | Foldly `pdf-handler`/`office_oxide`/`canvas-core` | **不实现** | V1 范围外 | 0 |
| 中文 NER（ONNX） | — | **自研集成（M2）** | 模型授权+离线打包 | 8–12 人日 |
| Legacy 转换层（.doc→.docx、.xls→.xlsx） | Foldly `officecli::commands::convert`（`ref/Foldly/crates/officecli/src/commands/convert.rs:41-46`）+ `office_oxide` | **参考后适配（M2.5）** | 需求变更 2026-12-15；转换式兼容，输出现代格式 | 10–15 人日 |
| CFB 只读文本提取器（.doc/.xls 验证用） | 无上游实现 | **自研（M2.5）** | 转换保真对比兜底（`LEGACY_FORMAT_PLAN.md` §3.2） | 5–8 人日 |
| Legacy 二进制写回（.doc/.xls 原格式输出） | 无 | **V1 不实现** | 二进制 writer +25–40 人日、格式损坏风险高；待用户决策 | 0（V1） |

**合计（M1–M3）：约 70–113 人日**（含 M2.5 Legacy 兼容层 15–23 人日；若用户要求 .doc/.xls 原格式写回，再 +25–40 人日）。

---

## 3. M0 出口决策点（全部闭合）

| # | 决策点 | 结论 | 依据 |
|---|---|---|---|
| 1 | 模块边界 | 见第 2 节判定表 | 本文档 |
| 2 | 是否依赖 Foldly | **否**；参考后重写 | 第 1 节；Foldly 含服务端/MCP（`Cargo.toml:3-16`） |
| 3 | TextOffsetMap / OfficeDocument 接口 | **定稿** | `OOXML_MODULE_DESIGN.md` §2、§7（字节偏移、分区 span、stable_id） |
| 4 | XPath 是否必要 | **不采用**，自研 NodePath | `RUST_DEPENDENCY_PLAN.md` §3 |
| 5 | V1 支持范围 | **已界定** | `OFFICE_ENGINE_TEST_PLAN.md` §1 与 `DOCX_SUPPORT_SCOPE.md`（revisions/numbering/glossary 支持；文本框/SmartArt/域代码等 → `INCOMPLETE`） |
| 6 | Legacy 输入的输出格式 | **待用户决策**（推荐：升级为 .docx/.xlsx） | `LEGACY_FORMAT_PLAN.md` §5；不阻塞 M1，阻塞 M2.5 |

---

## 4. 移植合规要点（详见 `docs/LICENSE_AUDIT.md`）

- 两上游均 Apache-2.0；默认「参考后重写」→ 义务集中在 NOTICE 保留 + 逐文件来源登记 + 不用商标。
- 每个参考文件登记：我方路径 / 上游仓库@SHA+路径 / 方式(A/B/C) / 改动说明（`LICENSE_AUDIT.md` §5 模板）。
- Foldly 源码无 SPDX 头 → 我方文件主动加 `SPDX-License-Identifier: Apache-2.0` + 来源注释。

---

## 5. 风险与应对

| 风险 | 影响 | 应对 | 状态 |
|---|---|---|---|
| 上游 PPTX span 重复计数 | 偏移错位、替换错位 | 我方分区 span 设计 + 断言 | 已规避（`OOXML_MODULE_DESIGN.md` §1.2） |
| char vs byte 偏移混用 | 掩码错位 | 统一 UTF-8 字节 + 换算 API | 已决策 |
| 跨 Run 替换破坏格式 | 文档显示异常 | 切分保留 rPr + 空 run 清理 + 样式策略定稿 | 待测试（T4/T5 §8.4） |
| SharedStrings 多引用 | 误改其他单元格 | V1 按单元格拆分替换 + 测试 | 待实现（§8.3） |
| 隐藏内容未处理 | 脱敏不完整 | 部件清单 + `INCOMPLETE` 标记 + 二次扫描 | 已设计（TEST_PLAN §3） |
| 离线构建失败 | 不能部署隔离环境 | cargo vendor + lock + 断网 CI | 已设计（RUST_DEPENDENCY_PLAN §5） |
| Legacy 转换丢内容（页眉/文本框/对象） | 用户内容缺失 | 只读 CFB 提取对比 + `WARNING/INCOMPLETE`（`LEGACY_FORMAT_PLAN.md` §3.2） | 已设计 |
| office_oxide 许可证/离线可用性未核实 | 阻塞 M2.5 | 联网 vendor 后核实；不可用则自研最小转换器 | 待办 |
| 许可证污染 | 发行风险 | 来源登记 + cargo-deny 白名单 | 已设计（LICENSE_AUDIT） |

---

## 6. M1 输入条件（下一步：OOXML Core）

开工前必须满足：
1. 本文档 + `OOXML_MODULE_DESIGN.md` + `TEST_PLAN` 经用户评审确认；
2. git 首次提交完成（M0 文档入库）；
3. `tests/office/` 语料目录就绪（100 份正常语料 + 20 份边界/损坏/恶意语料）。

M1 交付：纯 Rust `ooxml-core` 库（ZIP 读写、XML 解析、Relationship、ContentTypes、部件注册、完整性验证），验收见 `docs/M0_PLAN.md` §11。

---

## 7. 交付物清单（M0 全部完成）

| 文档 | 状态 |
|---|---|
| `docs/M0_PLAN.md` | ✅ |
| `docs/OFFICECLI_FEATURE_MATRIX.md` | ✅ |
| `docs/OOXML_MODULE_DESIGN.md` | ✅ |
| `docs/LICENSE_AUDIT.md` | ✅ |
| `docs/RUST_DEPENDENCY_PLAN.md` | ✅ |
| `docs/OFFICE_ENGINE_TEST_PLAN.md` | ✅ |
| `docs/OFFICE_ENGINE_PORTING_PLAN.md` | ✅（本文） |
| `research/UPSTREAM_SNAPSHOT.md` | ✅ |
