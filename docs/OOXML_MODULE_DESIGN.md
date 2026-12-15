# OOXML_MODULE_DESIGN —— 文本映射与写回设计（M0 / T4+T5）

> 状态：**初稿（2026-12-15）**｜证据格式：`ref/<仓库>/<路径>:<行号>`
> 本文档定稿 `TextOffsetMap` 设计方向、三格式映射规则、跨 Run 替换算法、写回与完整性验证方案，供 M1 直接实现。

---

## 0. 范围

- T4：文本提取与偏移映射（DOCX / XLSX / PPTX）。
- T5：文本修改写回、格式保留、文件完整性验证。
- 不含：渲染、公式重算、PDF、GUI。

---

## 1. 三条核心结论

### 1.1 偏移口径：规范采用 UTF-8 字节偏移

- 上游 Foldly 用 **Unicode 字符偏移**（`ref/Foldly/crates/handler-common/src/text_map.rs:26`）。
- design.md M1 规格与 Rust `regex` 生态（`regex::Regex::find` 返回字节区间）都以 **UTF-8 字节偏移**为准。
- **决策**：`full_text: String` 内部一律用字节区间 `Range<usize>`；对外提供 `char_offset ↔ byte_offset` 换算 API（`str::char_indices`）。**禁止两套偏移混用**，接口文档必须写明单位。

### 1.2 span 必须「分区」：每字符恰好属于一个 span

- 上游 PPTX 实现疑似重复计数：先 push 整个 `shape.text`（`ref/Foldly/crates/pptx-handler/src/text_offset.rs:29`），再逐段 push `para.text`（同文件 `:42`），而 `Shape.text` 就是所有段落拼接（`ref/Foldly/crates/pptx-handler/src/dom_types.rs:26-29`）——同一段文字会进入 `full_text` 两次。
- **决策**：我方 `TextOffsetMap::spans` 必须满足：**有序、无重叠、连续覆盖 `full_text` 全部字节**（构造完成后做 debug 断言）。容器节点（shape/段落）不单独生成文本 span，只有**最小文本承载节点（run / cell）**生成 span；容器层级由路径表达。

### 1.3 写回：原始 zip 条目 raw copy，只替换改动 part

- 上游 `StreamingOxmlRewriter::rewrite_with_changes`（`ref/Foldly/crates/oxml/src/archive.rs:173`）明确「Copy every source entry except removals, swap in the bytes of replacements」（`:162`）：
  - 未修改条目走 `by_index_raw` + `raw_copy_file`（`archive.rs:270-271`），**压缩字节原样复制**；
  - 替换条目保留原压缩方式/时间戳/权限（`archive.rs:261-266`）；
  - tempfile + `persist` 原子落盘（`archive.rs:287`）；
  - 目标文件已存在则拒绝（`archive.rs:183`）→ 天然满足「原文件永不修改」。
- **决策**：M1 的 `ooxml-core` 直接采用该模式，指标「未修改 XML 部件字节保持率 100%」由此实现，并叠加 SHA-256 双重校验。

---

## 2. 核心数据结构（我方规格）

```rust
/// 逻辑文本 + 偏移映射。偏移一律为 full_text 的 UTF-8 字节区间。
pub struct TextOffsetMap {
    pub full_text: String,
    pub spans: Vec<TextSegment>,   // 有序、无重叠、连续覆盖 full_text
    pub meta: TextMapMeta,          // format / total_bytes / total_spans
}

pub struct TextSegment {
    pub logical_start: usize,      // 字节偏移，含
    pub logical_end: usize,        // 字节偏移，不含
    pub part_name: String,         // 如 "word/document.xml" / "xl/sharedStrings.xml"
    pub node_path: String,         // 如 "/body/p[3]/r[1]"、"/Sheet1!A1"、"/slide[2]/shape[1]/paragraph[3]/run[2]"
    pub stable_id: Option<String>, // 如 DOCX w14:paraId；编辑后重锚定用
    pub element_type: String,      // run | cell | shape-run | paragraph-break | ...
    pub node_text_start: usize,    // 在该节点自身文本内的字节起点（精确落点）
    pub node_text_end: usize,      // 在该节点自身文本内的字节终点
}
```

与 design.md 第 3.2 节的差异：

| design.md 原设计 | 本设计 | 原因 |
|---|---|---|
| `part_name` + `node_id` + `source_start/end` | `part_name` + `node_path` + `stable_id` + `node_text_start/end` | 上游验证：位置型 path 用于定位、稳定 ID（`w14:paraId`）用于编辑后重锚（`ref/Foldly/crates/handler-common/src/text_map.rs:34-42`）；node 内字节范围用于跨 Run 精确切分 |
| 未指定偏移单位 | **UTF-8 字节**，提供 char 换算 | 见 1.1 |
| 未指定 span 覆盖约束 | **分区、连续、无重叠** | 见 1.2 |

> 参考实现：Foldly `TextOffsetMap`/`OffsetSpan`（`ref/Foldly/crates/handler-common/src/text_map.rs:25-55`）与其 `find_span_at_offset`（`:90`）。

---

## 3. 三格式文本提取与映射规则

| 格式 | 文本承载节点 | 路径规则 | span 粒度 | 稳定 ID | 上游参考 |
|---|---|---|---|---|---|
| DOCX | `w:r`（run）内 `w:t` | `/body/p[i]/r[j]`；表格 `/body/tbl[i]/tr[j]/tc[k]...` | **run 级** | `w14:paraId`（`ref/Foldly/crates/docx-handler/src/text_offset.rs:25-28`） | `collect_text_spans`（`:132-144`） |
| XLSX | 单元格（含 sharedStrings 引用） | `/SheetName!A1`，公式文本常量 `:formula-literal[i]` 子 span | **cell 级**（文本单元格）/公式常量只读 span | 单元格地址即稳定 ID | `ref/Foldly/crates/xlsx-handler/src/text_offset.rs:22-45` |
| PPTX | `a:r`（run）内 `a:t` | `/slide[i]/shape[j]/paragraph[k]/run[l]` | **run 级**（修正上游只到段落） | 无原生 ID，用路径 + shape `id`（`ref/Foldly/crates/pptx-handler/src/dom_types.rs:19-24`） | `ref/Foldly/crates/pptx-handler/src/text_offset.rs:26-43` |

补充规则：
- 段落/换行以独立 span 表示（`element_type = "paragraph-break"`），不混入文本 span。
- **不支持的载体必须计入 `INCOMPLETE`**：文本框、SmartArt、图表标题、域代码、扩展批注等（V1 范围由 `docs/OFFICE_ENGINE_TEST_PLAN.md` 与 `docs/DOCX_SUPPORT_SCOPE.md` 界定）；tracked revisions 文本与作者属性已纳入 V1。
- XLSX 的 display_value 与公式文本分离（上游 `xlsx-handler/src/text_offset.rs:38-45`），公式文本常量只读纳入识别，**公式串不得被替换**；命中公式常量的替换请求必须报告 `INCOMPLETE`。

---

## 4. 跨 Run 替换算法（T5 核心）

输入：`TextOffsetMap` + 识别结果（`full_text` 上的字节区间 + 实体类型 + 掩码结果）。

1. **区间 → span 列表**：`spans_for_range(range)`，取出所有相交 span。
2. **span 内切分**：把每个 span 对应的 run 在 `node_text_start/end` 处切分为「前缀 / 命中 / 后缀」三个 run（保留原 `rPr`/样式）。
3. **替换分配**：命中部分只在**第一个 span** 写入掩码文本，其余 span 的命中部分清空；掩码文本本身不做二次换算（与 `logical_text` 长度无关）。
4. **样式策略**：掩码文本继承「首个被替换字符所在 run」的 `rPr`；跨 span 时后续 run 保留原样式但文本为空 → 规则 5 清理。
5. **清理**：删除空 run（`<w:r>` 无文本且无 `br`/`tab` 等）；相邻同 `rPr` 的 run 合并；保证文档不含 `<w:t></w:t>` 残骸。
6. **一致性映射**：同一实体（跨文件/跨文档）→ 同一掩码，映射在 `full_text` 层统一决定，替换阶段只执行，不再计算。
7. **重锚定**：替换会改变字符数 → 旧偏移失效。批量替换**一次性**在内存完成后统一写回；需要增量编辑时用 `stable_id`（paraId）+ 路径重定位，不用旧偏移。

参考：Foldly find/replace 只做到字符串级（`ref/Foldly/crates/handler-common/src/find_replace.rs:77,129`），**跨 run 精确写回我方必须自研**（对应 design.md「跨 Run 替换破坏格式」风险）。

---

## 5. 写回与完整性验证（T5）

### 5.1 写回流程（采用上游模式）

1. 读入时为每个 zip 条目记录 `name + uncompressed SHA-256`。
2. 只生成「实际修改的 part」的新字节（如 `word/document.xml`、`xl/sharedStrings.xml`）。
3. 用 `StreamingOxmlRewriter` 模式重建 zip：未修改条目 `raw_copy_file`，修改条目替换字节并保留原压缩/时间戳/权限。
4. tempfile 写完 → 结构校验 → `persist` 到输出目录（**输出目录必须与输入目录不同；目标已存在则报错，不覆盖**）。

### 5.2 验证（三指标落地）

| 指标 | 实现 |
|---|---|
| 支持范围内文本提取覆盖率 100% | `extract_text_with_offsets` 后与「部件清单」比对；范围内部件必须出现在 `spans` 的 `part_name` 集合中 |
| 脱敏替换正确率 100% | 二次扫描：输出文件重新提取 `full_text`，按同规则识别，敏感实体残留 → `INCOMPLETE` |
| 未修改 XML 部件字节保持率 100% | raw copy 保证压缩字节一致；另对未修改 part 做 SHA-256 前后对比，不一致 → `WARNING` 或失败 |

报告状态严格区分：`PASS` / `WARNING`（不确定内容或格式变化）/ `INCOMPLETE`（未处理载体、解析失败、验证未完成）。

---

## 6. 安全边界（借鉴上游实现）

| 项 | 上游做法 | 我方要求 |
|---|---|---|
| ZIP 炸弹 | 条目数、解压总字节、压缩比三重上限（`ref/Foldly/crates/oxml/src/archive.rs:294-325`） | 同等限制 + 超限报 `INCOMPLETE` |
| 路径穿越 | 条目名校验，拒绝绝对路径/非 Normal 组件（`archive.rs:334+`，`validate_entry_name`） | 同等校验 |
| 原文件保护 | 目标已存在即报错（`archive.rs:183`）；tempfile + persist（`:287`） | 同等；输出只写新文件 |
| 结构校验 | 写完后 `validate_structure`（`archive.rs:286`） | 必须包含 `[Content_Types].xml`、`_rels/.rels`、主文档 part |

---

## 7. 接口草案（M1 实现口径）

```rust
pub trait OfficeDocument {
    fn open(path: &Path) -> Result<Self> where Self: Sized;
    fn extract_text(&self, options: &ExtractOptions) -> Result<TextOffsetMap>;
    fn apply_replacements(&mut self, replacements: &[TextReplacement]) -> Result<ApplyReport>;
    fn validate(&self) -> Result<ValidationReport>;
    fn save(&mut self, output: &Path) -> Result<SaveReport>; // 目标存在则 Err
}

pub struct TextReplacement {
    pub range: Range<usize>,   // full_text 字节区间
    pub entity_type: EntityType,
    pub replacement: String,   // 已完成掩码与一致性映射
}
```

---

## 8. 待验证问题（进入 M1 前必须闭合）

1. **PPTX 重复 span 缺陷**：用样例确认上游 `full_text` 是否重复计入 shape 文本（`text_offset.rs:29,42` 与 `dom_types.rs:26-29`）；我方设计已规避。
2. **char ↔ byte 换算 API** 边界（emoji、组合字符、代理对）。
3. **XLSX SharedStrings**：同一字符串被多单元格引用时，替换必须**复制出新字符串项**还是影响所有引用？（V1 建议：按单元格独立替换 → 拆分 sharedStrings 项；必须写测试）。
4. **跨 Run 替换的 rPr 继承**：首 run 样式继承 vs 各 run 保留原样式，选型需在 `docs/OFFICE_ENGINE_TEST_PLAN.md` 固定。
5. **元数据脱敏**：`docProps/core.xml`（作者、最后修改者）与 EXIF 类属性的处理位置。
6. **覆盖范围**：页眉/页脚、批注、numbering/glossary、tracked revisions 文本与作者属性进 V1；文本框、SmartArt、图表标题等不进 V1 时必须可检测并标 `INCOMPLETE`。

---

## 9. 与 design.md 的差异汇总

| design.md | 本设计 | 依据 |
|---|---|---|
| TextOffsetMap「从 OfficeCLI 移植」 | 参考 Foldly 后**重新设计** | 证据见 `docs/OFFICECLI_FEATURE_MATRIX.md` 勘误 1 |
| `node_id` + `source_start/end` | `node_path` + `stable_id` + `node_text_start/end` | 上游 paraId 重锚实践（`text_map.rs:34-42`） |
| 未规定 span 覆盖约束 | 分区/连续/无重叠，最小文本节点粒度 | 上游 PPTX 重复计数缺陷 |
| 「未修改部件字节保持 100%」作为目标 | 给出实现路径（raw copy + SHA-256） | `archive.rs:270-271` |
