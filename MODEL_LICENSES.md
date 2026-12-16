# MODEL_LICENSES —— 本地模型与运行时资产清单

当前状态（2026-12-15）：**未捆绑中文 NER 模型**。

- `redactor-onnx` 只实现 Provider 接口和 BIO 解码器。
- 没有 `model.onnx`、tokenizer 或 ONNX Runtime 二进制时，`OnnxNerProvider` 明确返回 `RuntimeUnavailable`，管线报告 `INCOMPLETE`。
- 任何模型、tokenizer、运行时都必须是本地文件，必须在打包前完成商业分发、离线使用和训练数据授权审查。
- 禁止运行时下载、云端推理、远程许可以及自动更新。

模型资产到位后，应在本文件登记：模型名称、版本、来源、模型许可证、tokenizer 许可证、训练数据授权、CPU runtime 许可证、SHA-256 和打包路径。

## 候选资源审查记录

| 资源 | 状态 | 结论 |
|---|---|---|
| `zhangyvjing/espejo-redact-v3-12l-int8`（Espejo v3 INT8 ONNX PII/NER） | 已发现，未纳入发行包 | 模型说明明确写有「License 未定稿；推理代码按现状提供用于评估」。在获得明确商业分发、离线使用授权前，不得捆绑或启用。 |

Espejo 候选包声称包含 `model.int8.onnx`、`tokenizer.json`、`remapper.json`、`runtime_config.json` 等文件，并提供 SHA-256 校验值；但由于许可证未闭合，本项目不把它视为可用生产资产。
