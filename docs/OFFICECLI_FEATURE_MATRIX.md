# OFFICECLI_FEATURE_MATRIX —— 上游功能矩阵（M0 / T2+T3）

> 状态：**初稿（2026-12-15）**｜快照见 `research/UPSTREAM_SNAPSHOT.md`
> 证据格式：`ref/<仓库>/<路径>:<行号>`；行号对应快照中的 commit SHA。
> 本文档回答：上游有哪些能力、我方需要哪些、每项如何处置（移植 / 参考后重写 / 自研 / 不实现）。

---

## 1. 三条关键勘误（修正 design.md 的假设）

| # | design.md 原假设 | 实际情况 | 影响 |
|---|---|---|---|
| 1 | 「TextOffsetMap 是 OfficeCLI 的能力，重点移植」 | **OfficeCLI（C#）源码中无 TextOffsetMap**（`grep TextOffsetMap ref/OfficeCLI/src` 0 命中）；它是 **Foldly（Rust）** 的实现：`ref/Foldly/crates/handler-common/src/text_map.rs:25,55` | 移植源应从「OfficeCLI」改为「Foldly」；且应**参考后重新设计**，不是移植 |
| 2 | OfficeCLI 提供精确的字符范围→XML 定位 | OfficeCLI 定位机制是 **1-based 路径索引**（`ref/OfficeCLI/src/officecli/Core/PathIndex.cs:21-27`），文本是按行的 view（`ref/OfficeCLI/src/officecli/Handlers/Word/WordHandler.View.cs:333`），无字符级偏移映射 | 我方 `TextOffsetMap` 必须自研设计，不能指望上游 |
| 3 | Rust 版是「CLI，追求与 C# 命令级兼容」 | `RainLib/OfficeCli-rust` 已改名 **Foldly**，演进为「工作台 + Rust 文档引擎」13-crate Workspace（含服务端/编辑器/MCP） | T3 审计范围必须收敛到文档引擎 crate，排除服务端与 MCP |

---

## 2. 仓库概况

| 项 | ref/OfficeCLI | ref/Foldly |
|---|---|---|
| 形态 | C#/.NET 10 单二进制 CLI | Rust 13-crate Workspace（引擎 + 工作台） |
| 规模 | 371 `.cs` / 约 284,083 行 | 303 `.rs` / 约 266,769 行 |
| 许可证 | Apache-2.0（`LICENSE`+`NOTICE`+`THIRD-PARTY-NOTICES.txt`） | Apache-2.0（`ref/Foldly/Cargo.toml:22`、`LICENSE`） |
| 锁文件 | — | **无 `Cargo.lock`** |
| 对我方价值 | **看架构与算法思路**（.NET 代码不复制） | **看纯 Rust 实现**（只取文档引擎 crate，参考后重写） |

---

## 3. 功能移植矩阵（9 类能力）

| 能力 | OfficeCLI（C#）现状 | Foldly（Rust）现状 | Offline Redactor 需求 | 处置 |
|---|---|---|---|---|
| **1. OOXML ZIP 包处理** | `System.IO.Packaging`/`IPackage` + `ZipArchive` 读写（`ref/OfficeCLI/src/officecli/Core/RawXmlHelper.cs:972,1345,1442`） | `oxml` crate（3,353 行），依赖 `zip 2.x` | 打开/读取/修改/保存 DOCX/XLSX/PPTX 部件 | **参考后重写**（`zip` + `quick-xml`，纯 Rust） |
| **2. XML DOM 与 XPath** | 自定义 1-based 路径 + Generic XML 查询（`Core/PathIndex.cs:21-27`、`Core/GenericXmlQuery.cs`、`Core/AttributeFilter.cs`），非标准 XPath | 自定义 DOM（`docx-handler/src/dom_types`，`WordDom`） | 路径定位、命名空间、文本节点操作 | **自研**（沿用路径 ID 模型；`sxd-xpath` 暂不引入，T7 验证必要性） |
| **3. 文档文本提取** | 三层架构 semantic view：`ViewAsText/ViewAsTextJson`（`Handlers/Word/WordHandler.View.cs:333,1041`） | `DocumentHandler::view_as_text` 等（`ref/Foldly/crates/handler-common/src/document_handler.rs:15-29`） | 正文、表格、单元格、Shape、备注、批注 | **参考后重写**（按格式裁剪到脱敏所需范围） |
| **4. 文本偏移映射** | **无**字符级映射（见勘误 1） | `TextOffsetMap`：Unicode 字符偏移 + 文档路径 ID + 稳定元素 ID（`w14:paraId`）（`handler-common/src/text_map.rs:25-55,90`；`docx-handler/src/text_offset.rs:25-28`） | **核心**：识别结果定位回 XML，跨 Run 替换 | **参考后重新设计**（M1 接口定稿；注意字符偏移 vs UTF-8 字节偏移） |
| **5. 文档修改与保存** | `set/add/remove` + Raw XML 写回；**只序列化已加载 part**，避免重写无关 XML（`Core/RawXmlHelper.cs:120,1025-1055`） | `DocumentHandler::set/add/remove/save`（`handler-common/src/document_handler.rs:46,96,128`）+ find/replace（`handler-common/src/find_replace.rs:77,129`） | 跨 Run 替换、格式保留、增量写回 | **参考后重写**（吸收「只写改动 part」思想，保未修改部件字节 100% 一致） |
| **6. 文档结构验证** | issues 视图 + `WordStrictAttributeSanitizer`（`Core/WordStrictAttributeSanitizer.cs`） | `validate()` 返回 `ValidationError`（`handler-common/src/document_handler.rs:122`） | ZIP 完整性、XML 合法性、未修改部件字节保持 | **自研增强**（`sha2` 校验 + 部件清单 + `PASS/WARNING/INCOMPLETE`） |
| **7. Office 渲染** | `Core/Rendering/`、`Handlers/Rendering/`、HtmlPreview、`ChartSvgRenderer` | `view_as_html/svg`（`document_handler.rs:31-35`）+ `canvas-core` | 脱敏不依赖渲染 | **不移植** |
| **8. Excel 公式计算** | `Core/Formula/FormulaParser.cs` | （引擎侧重结构，非重算） | 首版不重算公式；但公式文本不得被误改 | **不移植**（只保证不破坏） |
| **9. MCP / Agent / Skill** | `McpServer.cs`、`McpInstaller.cs`、`skills/`、`sdk/`、`npm/` | `officecli` 含 `mcp` 子命令、`skills/`、`sdk/`、`deploy/` | 与「完全离线桌面工具」冲突 | **不移植**（并列入硬性禁止项） |

---

## 4. Foldly crate → 我方模块判定表（T8 汇总前的初判）

| 上游 crate | 行数 | 判定 | 说明 |
|---|---|---|---|
| `oxml` | 3,353 | 参考后重写 | → 我方 `ooxml-core`（ZIP/XML/Relationship/ContentTypes/部件注册） |
| `handler-common` | 2,292 | **参考后重新设计** | `TextOffsetMap`（`text_map.rs:25-55`）与 find/replace（`find_replace.rs:77,129`）→ 我方 `text-mapping-engine` |
| `office-engine` | 7,861 | 参考 | `DocumentHandler` trait 形态（`document_handler.rs:10-131`）→ 我方 `OfficeDocument` 接口 |
| `docx-handler` | 27,966 | 参考后裁剪重写 | 跨 Run 映射重点（`text_offset.rs:8,25-28`）→ `docx-engine` |
| `xlsx-handler` | 19,644 | 参考后裁剪重写 | SharedStrings 与单元格文本定位重点 → `xlsx-engine` |
| `pptx-handler` | 16,202 | 参考后裁剪重写 | Shape / 富文本段落定位重点 → `pptx-engine` |
| `hcd-core` / `hcd-formats` / `hcd-docx` | 41,077 / 55,815 / 15,246 | **待 T4/T5 评估** | 体量大（合计 11 万行）；若为通用格式库，评估能否抽取子集，否则弃用 |
| `officecli` | 59,412 | 不移植 | CLI/MCP/批处理/Resident 层；我方自研极简 CLI |
| `pdf-handler` | 13,182 | 不移植 | V1 不做 PDF |
| `canvas-core` | 4,548 | 不移植 | 画布/白板 |
| `template-merger` | 171 | 不移植 | 模板合并，非脱敏需求 |

---

## 5. OfficeCLI（C#）值得借鉴的工程点（只看思路，不复制代码）

1. **三层架构**：semantic（view）/ query（get、set）/ raw XML（`ref/OfficeCLI/src/officecli/Core/IDocumentHandler.cs:65-78`）——可借鉴到我方接口分层。
2. **1-based 路径索引约定**（`Core/PathIndex.cs:21-27`）：路径位置与数组下标转换统一管理，避免 off-by-one。
3. **只序列化已加载/已改动 part**（`Core/RawXmlHelper.cs:1025-1055`）：直接对应我方「未修改 XML 部件字节保持率 100%」指标。
4. **严格属性清理**（`Core/WordStrictAttributeSanitizer.cs`）：写回时剔除脏属性，防文档损坏。
5. **格式处理器按类型拆分**（`Handlers/{Word,Excel,Pptx}`）：与我方 `docx/xlsx/pptx-engine` 对应。

> 合规提醒：C# 源码为 Apache-2.0，可参考；但本项目**不引入 .NET、不复制 C# 代码**，仅作设计参考，避免语言栈分裂。

---

## 6. 待验证问题（进 T4 / T5）

| # | 问题 | 归属 |
|---|---|---|
| 1 | Foldly 偏移是 **Unicode 字符数**（`text_map.rs:26`），design.md M1 规格是 **UTF-8 字节偏移**——必须统一口径并在接口文档中固定 | T4 |
| 2 | 跨 Run 替换时 span 拆分、样式继承、`paraId` 重锚定是否可靠 | T5 |
| 3 | XLSX SharedStrings 修改策略（共享字符串被多处引用时的替换安全性） | T4 |
| 4 | PPTX Shape 富文本段落的定位与替换 | T4 |
| 5 | Foldly `save()` 是否整包重写 zip（影响「未修改部件字节保持率 100%」） | T5 |
| 6 | 上游无 `Cargo.lock`；我方必须 vendor 依赖 + 提交 lock，保证离线构建 | T7 |
| 7 | `hcd-*`（11 万行）是否有可抽取的子集，或应完全自研 | T4/T5 |

---

## 7. 初步结论

1. **技术路线 C（纯 Rust 原生）可行**：Foldly 已用纯 Rust 实现三格式 handler + `TextOffsetMap` + find/replace，证明该路线成立。
2. **不应直接依赖 Foldly**：其已演进为工作台（服务端/编辑器/MCP/部署），面大且含网络能力；应**参考后重写**，只取算法与数据结构设计。
3. **design.md 的移植矩阵需修正**：`TextOffsetMap` 的来源是 Foldly 而非 OfficeCLI；OfficeCLI 的价值在架构与「只写改动 part」的写回策略。
4. **M1 的核心自研件是 `TextOffsetMap` + 替换写回**，必须先在 `docs/OOXML_MODULE_DESIGN.md` 定稿接口（T4/T5）。
