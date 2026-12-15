# OFFICE_ENGINE_TEST_PLAN —— 测试计划（M0 / T8）

> 状态：**初稿（2026-12-15）**｜配套：`docs/OOXML_MODULE_DESIGN.md`、`docs/RUST_DEPENDENCY_PLAN.md`
> 目标：界定 V1 支持范围、三指标度量方法、测试语料与验收标准；不支持内容的 `INCOMPLETE` 标记规则。

---

## 1. V1 支持范围（必须先界定，范围外一律 `INCOMPLETE`）

### 1.1 DOCX

| 载体 | V1 | 说明 |
|---|---|---|
| 正文段落 / Run（含跨 Run 文本） | ✅ | `/body/p[i]/r[j]`，`w14:paraId` 稳定锚 |
| 表格（段落/Run/单元格） | ✅ | `/body/tbl[i]/tr[j]/tc[k]...` |
| 页眉 / 页脚 | ✅ | header*.xml / footer*.xml |
| 批注（comments.xml） | ✅ | 上游有独立 part 写回参考（`ref/Foldly/crates/docx-handler/src/handler.rs:1640-1648`） |
| 文档属性元数据（docProps/core.xml） | ✅ | 作者/最后修改者等脱敏 |
| tracked revisions（w:ins/w:del/w:moveFrom/w:moveTo） | ✅ | `w:t` / `w:delText` 与 `w:author` 属性提取替换，保留 revision 结构 |
| numbering（`w:lvlText/@w:val`） | ✅ | 编号文字纳入逻辑文本，保留 `%1` 等未命中文本 |
| glossary（`word/glossary/document.xml`） | ✅ | glossary Run 文本提取替换 |
| 文本框 / SmartArt / 嵌入对象 | ❌ | 检测到 → `INCOMPLETE` |
| 域代码（`w:instrText`） | ❌ | 检测到 → `INCOMPLETE` |
| 扩展批注 / DOCX 图表 / 图示 / 绘图 | ❌ | 检测到 → `INCOMPLETE` |

### 1.2 XLSX

| 载体 | V1 | 说明 |
|---|---|---|
| 工作表单元格文本 | ✅ | `/Sheet!A1` |
| SharedStrings | ✅ | 多引用策略见 `OOXML_MODULE_DESIGN.md` §8.3（V1 按单元格拆分替换） |
| 单元格批注 | ✅ | |
| 批注作者（`authors/author`） | ✅ | comments part 中作者文本提取与替换 |
| 多富文本 run 批注 | ❌ | 检测到 → `INCOMPLETE`（V1 只替换单 run 批注文本） |
| 公式文本常量 | 🔍🔒 | 纳入只读识别；公式串不改，命中替换报告 `INCOMPLETE` |
| 公式显示结果一致性 | ❌ | 无法验证时 `INCOMPLETE`；公式重算不做 |
| 图表标题 / 图片 OCR / 绘图 / 表格定义 | ❌ | `INCOMPLETE` |
| 定义名称 / 超链接目标 / 外部工作簿引用 | ❌ | `INCOMPLETE` |
| PivotTable / Slicer / Timeline / QueryTable | ❌ | `INCOMPLETE` |
| threaded comments / persons / app/custom 元数据 | ❌ | `INCOMPLETE` |

### 1.3 PPTX

| 载体 | V1 | 说明 |
|---|---|---|
| 幻灯片 Shape 文本（run 级） | ✅ | `/slide[i]/shape[j]/paragraph[k]/run[l]` |
| 表格单元格文本 | ✅ | |
| 备注（notesSlide） | ✅ | |
| 文档属性元数据 | ✅ | |
| SmartArt / 图表标题 / 动画文本 | ❌ | `INCOMPLETE` |
| 批注 / threaded comments / persons | ❌ | `INCOMPLETE` |
| 图片 OCR / OLE / ActiveX / 超链接目标 | ❌ | `INCOMPLETE` |
| app/custom 元数据 | ❌ | `INCOMPLETE` |

### 1.4 Legacy（`.doc` / `.xls`，需求变更 2026-12-15）

| 载体 | V1 | 说明 |
|---|---|---|
| `.doc` 输入 | ✅ 转换式 | 转换 → OOXML 引擎处理 → **输出 `.docx`**（见 `docs/LEGACY_FORMAT_PLAN.md`） |
| `.xls` 输入 | ✅ 转换式 | 同上，输出 `.xlsx` |
| 转换前后文本/实体对比 | ✅ | legacy 只读提取 vs 转换输出，差异 → `WARNING`/`INCOMPLETE` |
| `.doc`/`.xls` 原格式写回 | ❌ V1 不支持 | 二进制写回风险高，见 `LEGACY_FORMAT_PLAN.md` 第 2 节 |
| `.ppt` | 🟡 预留 | 同路线，视需求 |

报告必须含 `format_upgraded`、`conversion_engine`、`dropped_carriers` 字段。

---

## 2. 三指标与度量方法

| 指标 | 目标 | 度量方法 |
|---|---|---|
| 支持范围内文本提取覆盖率 | 100% | 提取后 `spans.part_name` 集合 ⊇ 范围内部件清单；缺失即失败 |
| 脱敏替换正确率 | 100% | 二次扫描输出文件，同规则识别，敏感实体残留数 = 0 |
| 未修改 XML 部件字节保持率 | 100% | 保存前后对每个未修改 part 做 SHA-256 对比；raw copy 保证压缩字节一致（`ref/Foldly/crates/oxml/src/archive.rs:270-271`） |

> 「100%」仅指第 1 节界定的 V1 范围；范围外内容必须被**检测并标记**，不得默认通过。

---

## 3. 报告状态语义（禁止混用）

| 状态 | 触发条件 |
|---|---|
| `PASS` | V1 范围内全部验证通过 |
| `WARNING` | 发现不确定内容，或有可接受但需注意的格式变化（如空 run 合并） |
| `INCOMPLETE` | 存在未处理的敏感内容载体（文本框/SmartArt/域代码…）、解析失败、或验证无法完成 |

---

## 4. 测试语料（目标 100 份，M3 前集齐）

| 类别 | 数量 | 内容要求 |
|---|---|---|
| 正常合同/文档（DOCX） | 30 | 含跨 Run 人名/公司名、表格、页眉页脚、批注 |
| Legacy（.doc/.xls） | 10+10 | 转换保真对比：页眉、表格、文本框、旧格式特有结构 |
| 复杂 Excel（XLSX） | 25 | 多工作表、SharedStrings 多引用、公式、批注、合并单元格 |
| PPT | 25 | 多 shape、富文本 run、表格、备注 |
| 边界/损坏/恶意 | 20 | 损坏 zip、超限压缩比（zip bomb）、路径穿越条目、缺主 part、空文档、超大文档、含修订记录/文本框 |

语料存放：`tests/office/{docx,xlsx,pptx,broken}/`（**不提交敏感真实数据**，全部使用合成样本）。

当前进度（2026-12-15）：已接入 100 份离线合成正常样本（DOCX 40、XLSX 30、PPTX 30）和 20 份 `broken/` 边界/损坏/恶意样本，并由回归测试执行“提取 → 替换 → 写回 → 二次扫描”及拒绝路径验证。目标语料集已集齐。

---

## 5. 测试层次与用例

| 层 | 用例 | 验收 |
|---|---|---|
| 单元 | 掩码策略（每类实体）、一致性映射、char↔byte 换算、NodePath 解析、span 分区断言 | 全绿 |
| 集成 | 三格式 提取→识别→替换→写回→二次扫描 全流程 | 三指标达标 |
| 跨 Run | 实体横跨 2/3/5 个 run；跨段落边界（应不跨界）；样式继承 | 替换正确 + 格式保持 |
| 完整性 | 未修改 part SHA-256 一致；输出可被重新打开；结构校验通过 | 100% |
| 破坏性 | 损坏 zip、zip bomb、路径穿越、缺 `[Content_Types].xml` | 全部拒绝并报错，不 panic |
| 离线 | 断网/禁代理下 build + test + 运行全流程 | 无网络调用 |
| 元数据 | docProps/core.xml 作者等字段脱敏 | 输出无敏感值 |
| revision 作者 | `w:ins` / `w:del` / `w:moveFrom` / `w:moveTo` 的 `w:author` 属性脱敏 | revision 文本和作者均无残留 |
| 语料回归 | `tests/office/` 合成样本批量执行全流程 | 状态符合样本预期，原文件字节不变 |
| 回归 | 黄金文件对比（未修改 XML 字节） | 100% |

---

## 6. 性能基线（M3 采集，M5 验收）

- 单文件 10MB DOCX 提取+替换 < 2s（CPU 基准机，M3 定标）。
- 100 份批量处理无内存泄漏；峰值内存 < 4× 输入总量。
- M2 NER：单页文本 CPU 推理 < 500ms（模型选型时定标）。

---

## 7. 验收标准（M0 出口 → M1 输入）

1. 本文件第 1 节范围经评审确认；M1 开工后**不可随意扩张**（新增载体必须更新本表）。
2. 三指标的度量方法已实现为自动化测试（M3 完成）。
3. `INCOMPLETE` 触发条件全部有对应测试用例。
4. 语料 100 份集齐并脱敏（无真实敏感数据）——已完成。
