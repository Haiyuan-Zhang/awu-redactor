# M2_PLAN —— 文本映射与三格式引擎

> 阶段：**M2（文本映射与三个 Office Engine）**｜更新：2026-12-15
> 目标：在 `ooxml-core` 之上完成 DOCX / XLSX / PPTX 的文本提取、偏移映射、跨 Run/跨节点替换规划与写回。
> 交接文档：`docs/HANDOVER.md`。

---

## 1. 已完成：M2 基础层与 DOCX 核心

| 能力 | 文件 | 状态 | 验证 |
|---|---|---|---|
| `TextOffsetMap`：UTF-8 字节偏移、连续无重叠 span 分区、node-local 范围校验 | `src/map.rs` | ✅ | `from_sources_builds_partitioned_map`、`map_validation_rejects_gaps_and_bad_node_ranges` |
| char ↔ byte 偏移换算（emoji、组合字符、UTF-8 边界） | `src/map.rs` | ✅ | `byte_and_char_offsets_handle_multibyte_text` |
| span 查询与逻辑区间投影 | `src/map.rs` | ✅ | `span_lookup_resolves_boundaries`、`range_projection_returns_logical_and_node_ranges` |
| 跨 Run/跨 span 替换规划（首 span 写掩码，后续 span 清空） | `src/map.rs` | ✅ | `cross_run_replacement_assigns_text_to_first_span_only` |
| 替换范围校验（越界、空区间、未排序、重叠） | `src/map.rs` | ✅ | `replacement_validation_rejects_empty_unsorted_and_overlapping_ranges` |
| `NodePath` 解析与 1-based 路径索引 | `src/path.rs` | ✅ | `node_paths_parse_and_render_one_based_indexes` |

测试：`crates/text-mapping-engine/tests/text_mapping.rs`（9 项全绿）。

### 1.1 `office-engine` 公共接口

| 能力 | 文件 | 状态 |
|---|---|---|
| `OfficeDocument` 生命周期接口（open / extract / apply / validate / save） | `crates/office-engine/src/document.rs` | ✅ |
| `PASS` / `WARNING` / `INCOMPLETE` 严格报告状态 | `crates/office-engine/src/document.rs` | ✅ |
| 三格式主 part 注册 | `crates/office-engine/src/registry.rs` | ✅ |

### 1.2 `docx-engine` 核心

| 能力 | 文件 | 状态 | 验证 |
|---|---|---|---|
| WordprocessingML run 级提取（正文、表格、页眉/页脚、脚注/尾注、批注 part） | `document.rs`、`runs.rs` | ✅ | `extracts_cross_run_text_with_run_and_paragraph_spans`、`table_runs_get_cell_scoped_paths` |
| tracked revisions 文本、`w:delText` 和 revision 作者属性 | `runs.rs`、`revisions.rs` | ✅ | `tracked_revision_text_and_authors_are_replaced_without_losing_history` |
| `w14:paraId` 稳定锚与 `/body/p[i]/r[j]` 类路径 | `runs.rs` | ✅ | `table_runs_get_cell_scoped_paths` |
| 段落/部件边界独立 span，替换跨边界拒绝 | `runs.rs` | ✅ | `rejects_replacement_crossing_paragraph_break` |
| 跨 Run 替换、空 run 清理、保留未匹配后缀 | `runs.rs` | ✅ | `replaces_cross_run_text_and_preserves_unmodified_parts`、`partial_cross_run_replacement_keeps_unmatched_suffix` |
| 未修改 ZIP 部件字节保持写回 | `document.rs` + `ooxml-core::rewrite` | ✅ | `replaces_cross_run_text_and_preserves_unmodified_parts` |
| 文本框、SmartArt、域代码检测为 `INCOMPLETE` | `revisions.rs` | ✅ `INCOMPLETE` | `textboxes_smartart_and_field_instructions_are_formally_incomplete` |
| `docProps/core.xml` 元数据提取/替换（作者、最后修改者、标题、主题、描述、关键词等） | `metadata.rs` | ✅ | `extracts_and_replaces_core_metadata_without_touching_word_body` |
| XML 转义、`xml:space`、空 run 清理 | `runs.rs` | ✅ | `escapes_xml_text_and_preserves_explicit_whitespace` 等 3 项 |
| numbering `w:lvlText` / glossary Run 文本提取替换 | `runs.rs`、`parts.rs` | ✅ | `numbering_and_glossary_text_are_extracted_and_replaced` |
| 扩展批注 / DOCX 图表等不支持载体检测 | `parts.rs` | ✅ `INCOMPLETE` | `comment_extensions_and_docx_charts_are_formally_incomplete` |

DOCX 测试：`crates/docx-engine/tests/docx_engine.rs`（14 项全绿）。

### 1.3 `xlsx-engine` 核心

| 能力 | 文件 | 状态 | 验证 |
|---|---|---|---|
| 工作簿/Sheet 关系解析，含隐藏 Sheet 顺序 | `workbook.rs` | ✅ | `shared_string_replacement_is_split_per_cell` |
| SharedStrings、Inline String、普通文本单元格提取 | `cells.rs`、`shared_strings.rs` | ✅ | `shared_string_replacement_is_split_per_cell`、`inline_string_replacement_updates_only_worksheet` |
| 同一 SharedStrings 项多单元格引用时按单元格拆分新项 | `shared_strings.rs` | ✅ | `shared_string_replacement_is_split_per_cell` |
| 公式文本常量只读提取；公式单元格/显示结果一致性无法验证时报告 `INCOMPLETE` | `cells.rs`、`document.rs` | ✅ | `formula_cells_are_read_only_and_reported_incomplete`、`formula_literal_replacement_is_read_only_and_reported_incomplete` |
| 只修改 worksheet / sharedStrings 实际变化部件 | `document.rs` + `ooxml-core::rewrite` | ✅ | `inline_string_replacement_updates_only_worksheet` |

| 单元格批注文本提取与独立替换 | `comments.rs` | ✅ | `comments_are_extracted_and_replaced_independently` |
| 批注作者（`authors/author`）提取与独立替换 | `comments.rs` | ✅ | `comment_authors_are_extracted_and_replaced` |
| `docProps/core.xml` 元数据提取与独立替换 | `metadata.rs` | ✅ | `xlsx_core_metadata_is_extracted_and_replaced` |
| 图表/绘图载体检测为 `INCOMPLETE` | `parts.rs`、`document.rs` | ✅ `INCOMPLETE` | `chart_and_drawing_parts_are_reported_incomplete` |

XLSX 测试：`crates/xlsx-engine/tests/xlsx_engine.rs`（10 项全绿）。

### 1.4 `pptx-engine` 核心

| 能力 | 文件 | 状态 | 验证 |
|---|---|---|---|
| Slide / Notes / Layout / Master part 发现与稳定路径 | `presentation.rs` | ✅ | `extracts_shape_runs_notes_and_paragraph_breaks` |
| Shape、表格单元格、段落、run 级文本提取 | `runs.rs` | ✅ | `extracts_shape_runs_notes_and_paragraph_breaks`、`table_cell_runs_use_table_row_cell_paths` |
| 跨 Run 替换、空 run 清理、备注部件不误改 | `runs.rs` | ✅ | `replaces_cross_run_shape_text_without_touching_notes` |
| `docProps/core.xml` 元数据提取/替换 | `metadata.rs` | ✅ | `pptx_core_metadata_is_extracted_and_replaced` |
| 动画/过渡、媒体、图表/SmartArt 载体检测 | `document.rs`、`parts.rs` | ✅ `INCOMPLETE` | `animation_timing_is_reported_incomplete` |

PPTX 测试：`crates/pptx-engine/tests/pptx_engine.rs`（7 项全绿）。

---

## 2. 开工前设计符合性检查（2026-12-15）

以 `design.md` 文末最终结论为基准，当前代码需保持以下基本思想：

| 设计要求 | 当前状态 | 修正动作 |
|---|---|---|
| 逻辑文本与 XML 结构解耦，识别只处理逻辑文本 | ✅ `TextOffsetMap.full_text` 承载统一逻辑文本 | 文档中明确 `full_text` 即 `design.md` 的 `logical_text` 概念 |
| 逻辑偏移映射到源 part / node / node-local 范围 | ✅ `TextSegment` | 保持 UTF-8 半开区间，不允许混用字符偏移 |
| 支持跨 Run 逻辑文本 | ✅ span 分区 + 替换规划 | `docx-engine` 必须真正实现 run 切分，不能退化为字符串替换 |
| 格式保留、只修改必要 XML 部件 | ✅ `ooxml-core::rewrite` | `docx-engine` 只生成 `word/document.xml` 等实际修改 part 的新字节 |
| 原文件永不修改、原子输出 | ✅ `ooxml-core::rewrite` | 引擎层继续禁止覆盖输入文件 |
| 替换位置基于原始文本，避免偏移漂移 | ✅ `plan_replacements` 一次性规划 | 执行写回按 span/node-local 范围应用，必要时从后向前处理 |
| 不复制整个 OfficeCLI，不依赖外部进程/.NET | ✅ 纯 Rust Workspace | `docx-engine` 自研实现，仅参考公开结构与上游证据 |

结论：`text-mapping-engine` 的核心抽象与 `design.md` 一致；`docx-engine` 已落实跨 Run 切分和 XML 局部写回。M2 原生 OOXML 引擎、范围确认与语料回归已完成，M2.5 Legacy 兼容层也已完成，下一步进入 M3 脱敏引擎。

---

## 3. M2 完成项与已知限制

- [x] `office-engine` 公共生命周期与报告接口。
- [x] `text-mapping-engine` 基础层。
- [x] `docx-engine` run 级提取、跨 Run 替换、表格路径、修订/文本框检测、字节保持写回。
- [x] `docx-engine` 元数据提取/替换。
- [x] `docx-engine` revisions / numbering / glossary 范围闭合：支持文本和作者属性提取替换，明确不支持文本框/SmartArt/域代码/扩展批注/图表等 `INCOMPLETE`。
- [x] `xlsx-engine`：cell/SharedStrings/Inline String 提取；多单元格引用同一字符串时按单元格拆分替换。
- [x] `xlsx-engine` 批注作者（`authors/author`）提取/替换闭合。
- [x] `xlsx-engine` 公式文本常量只读提取，命中替换不写回并报告 `INCOMPLETE`。
- [x] `xlsx-engine` 图表/绘图不支持载体检测闭合。
- [x] `pptx-engine`：`a:r` run 级提取、表格/备注、元数据与不支持载体检测。
- [x] 三个引擎统一接入 `ooxml-core` 的字节保持写回与完整性校验。
- [x] `tests/office/` 100 份合成正常语料与 20 份边界/损坏/恶意语料回归已接入。
- [x] 将 `tests/office/` 正常语料扩充至 `OFFICE_ENGINE_TEST_PLAN.md` 目标 100 份（20 份 `broken/` 边界/损坏/恶意语料已接入）。
- [x] XLSX/PPTX 剩余载体正式范围确认：支持范围与 `INCOMPLETE` 载体已写入 `docs/XLSX_PPTX_SUPPORT_SCOPE.md` 并有引擎级回归。

### 3.1 当前已知限制（不得视为已完成）

- `docProps/core.xml` 已支持核心文本字段；日期/时间属性暂不参与文本脱敏。
- `w:ins` / `w:del` / `w:moveFrom` / `w:moveTo` 文本和 `w:author` 属性已纳入处理；revision ID/时间戳结构属性暂不参与文本脱敏。
- `word/numbering.xml` 的 `w:lvlText/@w:val` 与 glossary Run 文本已纳入处理。
- 文本框、SmartArt 风格 `AlternateContent`、`w:instrText`、扩展批注、DOCX 图表/图示/绘图/嵌入对象检测到后报告 `INCOMPLETE`，不会静默遗漏。
- XLSX 图表/绘图/表格/定义名称/超链接/Pivot/Slicer/Timeline/QueryTable、threaded comments/persons、app/custom 元数据报告 `INCOMPLETE`；公式文本常量只读识别，公式重算/显示结果一致性仍未完整验证；批注作者已支持提取/替换，多富文本 run 批注仍报告 `INCOMPLETE`。
- PPTX 批注、图表、SmartArt、动画/过渡、图片 OCR/OLE/ActiveX、超链接目标、app/custom 元数据报告 `INCOMPLETE`。
- `tests/office/` 已有 100 份离线合成 DOCX/XLSX/PPTX 正常语料和 20 份 `broken/` 边界/损坏/恶意语料，并接入回归。

---

## 4. 构建验证

```bash
CARGO_HOME=/tmp/cargo-home cargo test --offline
CARGO_HOME=/tmp/cargo-home cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

---

## 5. M2.5 Legacy 兼容层（已完成）

- [x] CFB/OLE2 只读解包与 `WordDocument` / `Workbook` 文本提取。
- [x] `.doc -> .docx`、`.xls -> .xlsx` 文本级升级输出，原文件不修改。
- [x] 报告字段：`format_upgraded`、`conversion_engine`、`dropped_carriers`、`legacy_text`、`converted_text`。
- [x] 输出 OOXML 由原生 DOCX/XLSX 引擎重新打开、提取和结构校验。
- [x] 10 份 `.doc` + 10 份 `.xls` 合成 CFB 回归，动态生成并覆盖转换、对比和原文件完整性。

已知限制：当前转换器是离线自研 `minimal-cfb-text-v1`，只保证文本级脱敏；legacy 样式、公式、图表、对象、修订等二进制载体进入 `dropped_carriers` / `INCOMPLETE`。
