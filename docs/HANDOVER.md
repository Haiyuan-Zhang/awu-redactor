# Offline Redactor 交接文档

> 版本：M2 / 2026-12-15  
> 状态：本次开发任务已结束，进入交接。  
> 规格来源：`design.md` 文末最终结论；`AGENTS.md` 为仓库执行约束；`docs/M2_PLAN.md` 为当前阶段记录。

---

## 1. 交接摘要

本次任务完成了纯 Rust Office 文档引擎的 M2 核心实现，覆盖：

- `ooxml-core`：OOXML ZIP/XML/Relationships/Content Types/完整性验证/字节保持写回。
- `text-mapping-engine`：逻辑文本、UTF-8 字节偏移、span 分区、跨 Run/跨节点替换规划。
- `office-engine`：三个引擎共用的生命周期接口和报告模型。
- `docx-engine`：WordprocessingML run、表格、页眉页脚、脚注尾注、批注文本、核心元数据。
- `xlsx-engine`：工作表单元格、SharedStrings、Inline String、批注文本、核心元数据。
- `pptx-engine`：Shape、表格、备注、Layout/Master、核心元数据。

所有三个格式都接入了 `ooxml-core` 的字节保持写回：未修改 ZIP 条目使用 raw copy，只有实际修改的 XML part 被替换，输出文件不覆盖输入文件。

---

## 2. 不可偏离的设计原则

1. **完全离线**：构建和运行都不联网；禁止 HTTP、遥测、自动更新、模型下载、远程许可证验证、MCP、云端 AI。
2. **纯 Rust 原生路线**：不依赖外部 OfficeCLI 进程、不依赖 .NET 运行时、不复制整个 OfficeCLI。
3. **逻辑文本与 XML 解耦**：识别只处理 `TextOffsetMap.full_text`，不需要了解 XML 结构。
4. **UTF-8 字节偏移**：所有逻辑范围统一为半开区间 `[start, end)`；字符偏移只能通过显式 API 转换。
5. **跨 Run/跨节点替换**：禁止把字符串替换作为主要写回机制。
6. **格式保持**：只修改发生变化的 XML part；未修改 part 字节保持率目标为 100%。
7. **原文件永不修改**：结果写入新路径，目标文件已存在时拒绝覆盖。
8. **`WARNING` 与 `INCOMPLETE` 严格区分**：不支持、未处理、无法验证的内容必须报告 `INCOMPLETE`。

---

## 3. 仓库结构

```text
.
├── AGENTS.md
├── design.md
├── Cargo.toml
├── Cargo.lock
├── crates/
│   ├── ooxml-core/
│   ├── text-mapping-engine/
│   ├── office-engine/
│   ├── docx-engine/
│   ├── xlsx-engine/
│   └── pptx-engine/
├── docs/
│   ├── M0_PLAN.md
│   ├── M1_PLAN.md
│   ├── M2_PLAN.md
│   ├── OOXML_MODULE_DESIGN.md
│   ├── OFFICE_ENGINE_TEST_PLAN.md
│   ├── OFFICE_ENGINE_PORTING_PLAN.md
│   ├── LEGACY_FORMAT_PLAN.md
│   └── HANDOVER.md
├── research/
│   └── UPSTREAM_SNAPSHOT.md
└── ref/                       # 上游源码参考副本，只读，不提交
```

---

## 4. 已完成模块

### 4.1 `ooxml-core`

- ZIP 读取与 zip bomb 资源限制。
- 路径穿越条目拒绝。
- Part 字节读取与 SHA-256 基线。
- `[Content_Types].xml`、`.rels` 解析。
- 包结构完整性验证。
- 原子写回。
- 未修改 ZIP 条目 raw copy。
- 修改 part 保留原压缩方式、时间戳、权限。

### 4.2 `text-mapping-engine`

- `TextOffsetMap`。
- span 必须有序、无重叠、连续覆盖 `full_text`。
- UTF-8 字节偏移与字符偏移转换。
- span 查询与逻辑区间投影。
- 跨 span 替换规划：第一个相交 span 写入替换文本，后续 span 清空命中部分。
- 替换范围越界、空区间、乱序、重叠检查。
- `NodePath` 1-based 路径解析。

### 4.3 `office-engine`

- `OfficeDocument`：
  - `open`
  - `extract_text`
  - `apply_replacements`
  - `validate`
  - `save`
- 统一报告状态：
  - `PASS`
  - `WARNING`
  - `INCOMPLETE`

### 4.4 `docx-engine`

已支持：

- 正文 run。
- 表格单元格中的段落/run。
- 页眉、页脚、脚注、尾注、批注文本。
- `w14:paraId` 稳定锚。
- 跨 Run 替换。
- 空 run 清理。
- XML 转义。
- `xml:space="preserve"`。
- `docProps/core.xml` 核心元数据。
- tracked revisions 文本、`w:delText` 和 revision 作者属性已支持提取替换。
- numbering `w:lvlText` 与 glossary Run 文本已支持提取替换。
- 文本框、SmartArt、域代码、扩展批注、DOCX 图表/图示/绘图/嵌入对象检测为 `INCOMPLETE`。

### 4.5 `xlsx-engine`

已支持：

- Sheet 关系解析，包括隐藏 Sheet。
- SharedStrings。
- Inline String。
- 普通文本/数值单元格。
- 同一 SharedStrings 项多单元格引用时按单元格拆分。
- 单元格批注文本与批注作者（`authors/author`）。
- `docProps/core.xml` 核心元数据。
- 公式单元格只读；无法完整验证时报告 `INCOMPLETE`。

### 4.6 `pptx-engine`

已支持：

- Slide、Notes、Layout、Master part 发现。
- Shape 文本。
- 表格单元格文本。
- 段落/run 级提取。
- 跨 Run 替换。
- 备注文本。
- `docProps/core.xml` 核心元数据。
- 动画、媒体、图表、SmartArt 等载体检测为 `INCOMPLETE`。

---

## 5. 测试状态

当前工作树最后一次完整验证：

```bash
cargo test --offline --workspace
```

结果：**69 项全部通过**。

分布：

| 模块 | 测试数 |
|---|---:|
| `ooxml-core` | 18 |
| `text-mapping-engine` | 9 |
| `docx-engine` | 14 |
| `xlsx-engine` | 10 |
| `pptx-engine` | 7 |
| `legacy-engine` | 4 |
| `redactor-core` | 1 |
| `redactor-recognition` | 2 |
| `redactor-onnx` | 2 |
| `redactor-config` | 1 |
| `redactor-pipeline` | 1 |

其他验证：

```bash
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
git diff --check
```

均已通过。

---

## 6. 已知限制

### DOCX

- revision ID、时间戳等非文本结构属性保留但暂不参与文本脱敏。
- 文本框、SmartArt、域代码：报告 `INCOMPLETE`。
- 扩展批注、DOCX 图表/图示/绘图/嵌入对象：报告 `INCOMPLETE`。
- `docProps/core.xml` 日期/时间属性暂不参与脱敏。

### XLSX

- 多富文本 run 批注暂不支持替换。
- 图表、绘图、表格定义、定义名称、超链接目标、外部引用、Pivot/Slicer/Timeline/QueryTable、threaded comments/persons、app/custom 元数据报告 `INCOMPLETE`。
- 公式文本常量已纳入只读识别；命中替换不写回并报告 `INCOMPLETE`。公式重算与显示结果一致性尚未完整验证。

### PPTX

- 批注、threaded comments/persons 不处理，报告 `INCOMPLETE`。
- 图表、SmartArt、动画/过渡文本报告 `INCOMPLETE`。
- 图片 OCR、OLE/ActiveX、超链接目标、app/custom 元数据不处理，报告 `INCOMPLETE`。

### 通用

- `tests/office/` 已接入 100 份离线合成正常语料和 20 份 `broken/` 边界/损坏/恶意语料回归。
- M2.5 Legacy 兼容层已完成：`.doc -> .docx`、`.xls -> .xlsx`、只读 CFB 文本提取和转换报告已接入。

---

## 7. 下一步建议

按优先级：

1. M3 核心识别、掩码、配置、批量管线、CLI `process/scan/doctor` 和 Espejo 本地 ONNX 推理已实现；补齐模型商业发行许可后，再闭合 NER 覆盖率与 `preview`/JSON 报告 CLI。

---

## 8. 交接注意事项

- `Cargo.lock` 必须随仓库提交。
- `ref/` 是用户手动 clone 的上游参考副本，只读，不提交。
- `ref/` 中的引用证据统一格式：`ref/<仓库名>/<路径>:<行号>`。
- 不要把 `INCOMPLETE` 标记成成功，也不要把未实现能力写成已完成。
- 每次继续开发前，先对照 `design.md` 文末最终结论和 `docs/M2_PLAN.md`。
- 正式交付文档 `SECURITY.md`、`OOXML_SUPPORT.md`、`MODEL_LICENSES.md` 尚未生成；后续必须说明数据处理范围、未处理内容和网络通信情况。

---

## 9. 当前工作树状态

本次任务结束时，工作树包含尚未提交的实现与文档变更：

- `crates/`
- `Cargo.toml`
- `Cargo.lock`
- `docs/M1_PLAN.md`
- `docs/M2_PLAN.md`
- `docs/LEGACY_FORMAT_PLAN.md`
- `AGENTS.md` 及相关 M0 文档更新
- `.gitignore` 更新

本次未创建 git commit。接手者应先阅读本文件、`AGENTS.md`、`design.md`、`docs/M2_PLAN.md`，再决定提交与下一里程碑。

---

## 10. 后续增量（阿悟文件脱敏工具 GUI / 发行）

- 产品中文名统一为「阿悟文件脱敏工具」，许可证切换为 MIT（LICENSE / NOTICE）。
- 新增 `crates/redactor-runtime` 共享执行层与 `apps/redactor-gui`（egui 0.35），CLI 二进制改名为 `awu-redactor` 并支持 `--config` 单一配置文件。
- 新增 macOS dmg / Windows NSIS + zip 打包脚本与 `.github/workflows/release.yml`，支持四平台构建、GitHub Release 与夸克网盘上传。
- 详见 `docs/RELEASE_PLAN.md`；官网产品页在独立仓库本地新增，尚未部署。
