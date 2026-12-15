# DOCX V1 Support Scope —— revisions / numbering / glossary 闭合

> 状态：M2 范围闭合（2026-12-15）  
> 依据：`design.md` 文末最终结论、`docs/OOXML_MODULE_DESIGN.md`、`docs/OFFICE_ENGINE_TEST_PLAN.md`。

## 1. 总原则

- 逻辑文本统一进入 `TextOffsetMap.full_text`，替换位置使用 UTF-8 字节半开区间。
- 只修改发生变化的 XML part；未修改 part 必须字节保持。
- 原文件永不修改，输出文件必须是新路径。
- 任何未处理、无法安全写回或无法完整验证的载体必须报告 `INCOMPLETE`，不得把输出标记为完整脱敏成功。

## 2. V1 已闭合支持

| 载体 | V1 处理范围 | 写回约束 |
|---|---|---|
| 正文、表格、段落、Run | `w:t` 文本，跨 Run 替换 | 保留 Run 样式，清理空 Run |
| tracked revisions | `w:ins` / `w:del` / `w:moveFrom` / `w:moveTo` 内的 `w:t`、`w:delText` | 保留 revision 包装结构和 `w:delText` 标签 |
| revision author | `w:ins` / `w:del` / `w:moveFrom` / `w:moveTo` 的 `w:author` 属性 | 只改属性值，不改 revision ID / date |
| 页眉、页脚、脚注、尾注、批注 | 对应 WordprocessingML part 的 Run 文本 | 只改实际命中 part |
| numbering | `word/numbering.xml` 中 `w:lvlText/@w:val` | 保留 `%1` 等未命中文本和 numbering 结构 |
| glossary | `word/glossary/document.xml` 中的 Run 文本 | 按普通 WordprocessingML Run 处理 |
| 文档核心元数据 | `docProps/core.xml` 文本字段 | 日期/时间字段暂不参与文本脱敏 |

## 3. V1 明确不支持但必须检测

以下载体不纳入文本替换；发现后报告 `INCOMPLETE`，验证状态不得为 `PASS`，对应 part 不做静默修改：

- 文本框：`w:txbxContent`
- SmartArt / `mc:AlternateContent`
- 域代码：`w:instrText`
- 扩展批注和人员部件：`word/commentsExtended.xml`、`word/commentsIds.xml`、`word/commentsExtensible.xml`、`word/people.xml`
- DOCX 图表、图示、绘图、嵌入对象：`word/charts/`、`word/diagrams/`、`word/drawings/`、`word/embeddings/`

## 4. 验收用例

- revisions：插入、删除、移动来源/目标文本和作者属性均能提取并替换，历史 revision 结构仍存在。
- numbering：`w:lvlText` 中的敏感文本可替换，模板占位符保持不变。
- glossary：glossary Run 文本可提取并替换。
- 不支持载体：文本框、SmartArt、域代码、扩展批注、图表等必须产生稳定 `INCOMPLETE` 证据。
- 写回：只修改命中 part，未修改 ZIP/XML part 字节保持率 100%。

## 5. 剩余风险

- revision ID、时间戳和非文本结构属性按结构保留，不纳入文本脱敏；若隐私策略要求日期匿名化，应另立任务。
- 图片 OCR、嵌入对象内部文本、SmartArt 图形文字仍超出 V1 范围。
