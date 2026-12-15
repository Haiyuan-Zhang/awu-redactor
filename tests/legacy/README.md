# Legacy CFB Corpus

M2.5 使用完全离线的 CFB 读取器和 `minimal-cfb-text-v1` 文本升级器。

`crates/legacy-engine/tests/legacy_engine.rs` 会动态生成 10 份 `.doc` 和 10 份 `.xls` 合成 CFB 样本，验证：

- CFB 格式检测；
- WordDocument / Workbook 文本提取；
- `.doc -> .docx`、`.xls -> .xlsx` 输出升级；
- `format_upgraded`、`conversion_engine`、`dropped_carriers` 报告字段；
- 原始 CFB 文件不被修改；
- 输出 OOXML 包可重新打开。

这些样本不包含真实敏感数据。正式离线交付仍需在 M3 前补充用户授权的真实 legacy 结构样本。
