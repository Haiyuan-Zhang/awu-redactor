# M3 —— 脱敏引擎实施记录

> 状态：**核心识别/掩码/批量管线已实现；ONNX 实际推理待本地模型与运行时资产闭合（2026-12-15）**

## 已完成

- `redactor-core`：实体类型、实体匹配、掩码策略、批次一致性映射。
- `redactor-recognition`：Regex 规则、用户词典、实体融合/重叠消解、可插拔 NER Provider。
- `redactor-onnx`：ONNX Provider 接口、BIO/BIOES 解码器、无本地 runtime 时明确 `INCOMPLETE`。
- `redactor-config`：本地 JSON policy/dictionary 配置。
- `redactor-pipeline`：DOCX/XLSX/PPTX 提取 → 识别 → 掩码计划 → 原生引擎写回 → 二次扫描；`.doc/.xls` 通过 M2.5 升级入口。
- `apps/redactor-cli`：`process`、临时输出 `scan` 和 `doctor` 本地环境检查入口。
- 掩码策略测试、Regex/词典融合测试、BIO 解码测试、配置测试、三格式批量管线测试。

## 未完成 / 阻塞

- `OnnxNerProvider` 尚未接入真实 ONNX Runtime：仓库没有经过许可证审计的中文 NER `model.onnx`、tokenizer 和 CPU runtime 资产。
- 离线约束禁止运行时下载或调用云端模型；当前没有模型时，管线必须报告 `INCOMPLETE`，不能宣称 NER 覆盖完整。
- 真实中文 NER 模型的精度、CPU 性能和商业分发许可证仍需在模型资产到位后评测。
- `redactor-cli` 的 `preview` / JSON 报告输出尚未展开，当前提供 `process` / `scan` / `doctor`。
- 已发现候选模型 `zhangyvjing/espejo-redact-v3-12l-int8`，但其模型卡明确写明许可证未定稿、仅提供评估使用；在授权闭合前不纳入运行时。

## 验收门槛

- [ ] 本地 `model.onnx` + tokenizer + runtime 入包并通过 `MODEL_LICENSES.md` 商用/离线许可审查。
- [ ] ONNX CPU 推理测试通过，且无网络下载。
- [ ] NER + Regex + 词典融合后，二次扫描敏感实体残留为 0。
- [ ] 批次一致性：同一实体跨文件掩码一致。
- [ ] 三格式 Office 回归、损坏文件回归和离线构建保持全绿。
