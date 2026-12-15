# Synthetic Office Corpus

这些文件全部由 `generate_corpus.py` 离线生成，仅用于 M2 回归测试，不包含真实敏感数据。

```bash
python3 tests/office/generate_corpus.py
python3 tests/office/generate_broken_corpus.py
```

当前正常语料共 100 份，另有 20 份边界/损坏/恶意样本：

- `docx/` 40 份：跨 Run、表格、修订、numbering、glossary、页眉/页脚/批注/元数据，以及文本框 `INCOMPLETE` 样本。
- `xlsx/` 30 份：SharedStrings/Inline String、隐藏 Sheet、批注作者、元数据、公式常量和图表/绘图 `INCOMPLETE` 样本。
- `pptx/` 30 份：跨 Run/表格/备注/元数据，以及动画、媒体、图表/SmartArt `INCOMPLETE` 样本。
- `broken/` 20 份：损坏 ZIP、空文件、路径穿越、zip bomb、资源上限、缺主部件、缺关系、坏 XML、坏 Content Types、未知格式。

测试通过文件名中的 `incomplete` 判断预期报告状态。100 份正常语料和 20 份边界语料均已接入回归。
