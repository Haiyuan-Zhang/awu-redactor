# XLSX / PPTX V1 Support Scope —— 剩余载体正式确认

> 状态：M2 范围闭合（2026-12-15）  
> 依据：`design.md` 文末最终结论、`docs/OFFICE_ENGINE_TEST_PLAN.md`、`docs/DOCX_SUPPORT_SCOPE.md`。

## 1. 统一语义

- `PASS` 只表示 V1 范围内文本提取、替换和验证完整通过。
- 任何未处理、只读或无法验证的敏感载体必须报告 `INCOMPLETE`。
- 不支持的 part 不做静默修改；未修改 ZIP/XML part 必须字节保持。
- 图片 OCR、外部 URL、公式重算和 Office 渲染不在 M2 V1 范围内。

## 2. XLSX

### 2.1 V1 已支持

| 载体 | 范围 |
|---|---|
| Workbook / Sheet | 所有 Sheet，包括隐藏 Sheet |
| 单元格文本 | SharedStrings、Inline String、普通文本单元格 |
| 单元格批注 | 单 run 批注文本 |
| 批注作者 | `authors/author` |
| 核心元数据 | `docProps/core.xml` 文本字段 |
| 公式文本常量 | 只读识别；公式串不改，命中替换报告 `INCOMPLETE` |

### 2.2 V1 明确不支持

以下内容必须检测并报告 `INCOMPLETE`：

- 多富文本 run 批注、threaded comments、persons。
- 公式显示结果、公式重算和公式/显示值一致性。
- 图表、绘图/文本框、图片 OCR、OLE/嵌入对象。
- 表格定义、定义名称、超链接目标、外部工作簿引用。
- PivotTable / PivotCache、Slicer、Timeline、QueryTable。
- `docProps/app.xml`、`docProps/custom.xml`、`customXml/`。

## 3. PPTX

### 3.1 V1 已支持

| 载体 | 范围 |
|---|---|
| Slide / Notes / Layout / Master | Shape 文本、表格单元格、段落/run |
| 备注 | notesSlide 文本 |
| 核心元数据 | `docProps/core.xml` 文本字段 |

### 3.2 V1 明确不支持

以下内容必须检测并报告 `INCOMPLETE`：

- 批注、threaded comments、persons。
- 图表、SmartArt、图示、嵌入式 Excel/OLE/ActiveX。
- 动画、过渡、视频、音频、图片 OCR。
- 超链接目标和外部 URL。
- `docProps/app.xml`、`docProps/custom.xml`、`customXml/`。

## 4. 验收要求

- XLSX/PPTX 剩余载体必须有引擎级 `INCOMPLETE` 回归用例。
- 不支持载体不得被误提取为已脱敏文本，也不得在保存后被静默改写。
- 任何未来扩大 V1 范围的动作，必须同步更新本文件、`OFFICE_ENGINE_TEST_PLAN.md`、`M2_PLAN.md` 和对应回归测试。
