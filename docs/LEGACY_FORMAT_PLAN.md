# LEGACY_FORMAT_PLAN —— 早期 Office 格式兼容方案（需求变更 2026-12-15）

> 需求来源（用户）：**Office 要兼容早期版本格式：`doc`/`docx`、`xls`/`xlsx`。**
> 状态：**M2.5 已实现（2026-12-15）**：legacy 输出采用 **A —— 升级为 `.docx`/`.xlsx`**；当前离线交付使用自研 `minimal-cfb-text-v1` 文本级转换器（见第 3.1 节）。

---

## 1. 范围界定

| 输入 | V1 支持 | 处理路线 |
|---|---|---|
| `.docx` | ✅ 原生 | OOXML 引擎（M1–M2） |
| `.xlsx` | ✅ 原生 | OOXML 引擎（M1–M2） |
| `.pptx` | ✅ 原生 | OOXML 引擎（M1–M2） |
| `.doc`（Word 97-2003） | ✅ **转换式兼容** | 转换 → OOXML 引擎（本方案） |
| `.xls`（Excel 97-2003） | ✅ **转换式兼容** | 转换 → OOXML 引擎（本方案） |
| `.ppt`（PowerPoint 97-2003） | 🟡 预留 | 同路线，M3 后视需求 |

---

## 2. 为什么不能原格式直接写回（.doc/.xls 保持二进制）

`.doc`/`.xls` 是 **OLE2/CFB 复合文档二进制**（WordDocument 流 / Workbook 流），与 OOXML（zip+XML）完全不同构：

- 原格式写回需要 CFB 容器写入器 + 二进制流（FIB/表格/字符串表）写回器，工作量约 +25–40 人日，且格式损坏风险高；
- 二进制流中字符编码（UTF-16LE/压缩字符）与偏移映射复杂，跨 Run（实为跨 PCD/PLCF 结构）替换极易破坏文档；
- 上游两个项目**都没有**纯 Rust 的 legacy 二进制读写器：Foldly 的 `hcd-formats` 无 OLE2/CFB 解析（grep 0 命中），其 legacy 支持是**转换**而非原格式编辑（`ref/Foldly/crates/officecli/src/commands/convert.rs:41-46`：`.doc → .docx`、`.xls → .xlsx`、`.ppt → .pptx`）。

---

## 3. 推荐架构：转换式兼容（V1）

```
.doc/.xls 输入
   │
   ├─ ① 只读文本提取器（CFB 读，不写）→ legacy_text（用于对比验证）
   │
   ├─ ② 转换器 → .docx/.xlsx（内存或临时文件）
   │        引擎：oxide（纯 Rust，V1 首选） / LibreOffice（可选高保真，外部进程）
   │
   └─ ③ OOXML 引擎 → 提取/识别/脱敏/写回 → 输出 .docx/.xlsx
              │
              └─ ④ 二次扫描 + legacy_text 对比 → 报告（含 FORMAT_UPGRADED / 差异告警）
```

### 3.1 转换引擎选型

| 引擎 | 保真度 | 依赖 | 决策 |
|---|---|---|---|
| `office_oxide`（纯 Rust，上游 `convert` 的 oxide 引擎） | 中低：可能丢样式/页眉/对象 | 纯 Rust crate | **未采用**：当前离线缓存无源码，避免引入未审计网络依赖 |
| LibreOffice（上游 `convert` 默认引擎） | 高（~1:1） | 外部进程 ~700MB | **可选**，不默认；违反「独立单文件」精神，若企业部署允许外部进程可作为高保真开关 |
| 自研 CFB→OOXML 最小转换器 | 低（仅文本+段落） | `cfb 0.14.0`（MIT） | **M2.5 当前实现**：只读 CFB 文本提取 + `.doc/.xls` 升级输出，报告 `dropped_carriers` |

### 3.2 保真度风险的兜底（脱敏安全优先）

转换可能丢内容（页眉/文本框/对象）。方向上**丢失 = 输出中不含 = 不泄漏**，但会造成用户内容缺失。兜底：

1. **只读 legacy 提取器**抽取原文文本（`legacy_text`）；
2. 转换后提取 `converted_text`，做包含性对比：`legacy_text` 中每个识别到的敏感实体必须能在输出中被验证已脱敏或已移除；
3. 差异或未覆盖 → 报告 `WARNING`（内容丢失）或 `INCOMPLETE`（疑似敏感载体未处理）；
4. 报告字段 `format_upgraded: true`、`conversion_engine`、`dropped_carriers: [...]`。

---

## 4. 里程碑调整

| 原路线 | 调整后 |
|---|---|
| M1 OOXML Core | 不变（本需求不影响） |
| M2 三个 Office Engine | 不变 |
| — | **M2.5：Legacy 兼容层**（转换器适配 + 只读 CFB 文本提取器 + 对比验证）已完成 |
| M3 脱敏引擎 | 不变，Pipeline 增加 legacy 入口 |

工作量增量：
- 自研最小转换器路线：已实现文本级 `.doc -> .docx` / `.xls -> .xlsx`；
- 只读 CFB 文本提取器：已实现；
- 真实 legacy 高保真结构样本仍需在 M3 前补充。

---

## 5. 决策记录（M2.5 已闭合）

| # | 问题 | 选项 | 推荐 |
|---|---|---|---|
| 1 | **legacy 输入的输出格式** | ✅ **已选 A**：升级为 `.docx`/`.xlsx` | 2026-12-15 用户确认；B（原格式写回）不做，除非未来另行立项 |
| 2 | 是否允许 LibreOffice 作为**可选**外部引擎 | 暂不引入 | 默认纯 Rust；高保真外部进程可在 M4/M5 另行评估 |
| 3 | office_oxide 依赖许可与能力 | 未采用 | 当前使用 `cfb 0.14.0`（MIT）+ 自研文本级转换器；`LICENSE_AUDIT.md` 已登记 |

---

## 6. 测试影响（`OFFICE_ENGINE_TEST_PLAN.md` 同步）

新增语料与用例：
- `.doc`/`.xls` 样本各 10 份（含页眉、表格、文本框、旧格式特有结构）；
- 转换保真用例：转换前后文本量/实体数对比；
- 输出格式断言：输出为 `.docx`/`.xlsx` 且报告含 `FORMAT_UPGRADED`；
- 二次扫描覆盖 legacy 转换输出。

---

## 7. 风险

| 风险 | 影响 | 应对 |
|---|---|---|
| 转换丢失页眉/对象中的敏感文本 | 用户内容缺失（不泄漏但不完整） | 3.2 兜底对比 + `WARNING/INCOMPLETE` |
| 转换引擎生成的 XML 与原生 OOXML 结构不同 | 偏移映射失效 | 转换输出走同一 OOXML 引擎，天然一致 |
| office_oxide 许可证/离线可用性 | 阻塞 | 先做依赖核实；不可用则自研最小转换器 |
| 用户要求保持 .doc 原格式 | 范围重估 | 第 5 节决策 1，需明确 |
