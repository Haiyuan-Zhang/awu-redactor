# MODEL_LICENSES —— 本地模型与运行时资产清单

当前状态（2026-12-16）：**已在本地研究目录下载 Espejo 模型并完成推理功能验证；尚未纳入发行包**。

- `redactor-onnx` 只实现 Provider 接口和 BIO 解码器。
- 没有 `model.int8.onnx`、tokenizer 或本地 ONNX Runtime 二进制时，`OnnxNerProvider` 明确返回 `RuntimeUnavailable`，管线报告 `INCOMPLETE`。
- 任何模型、tokenizer、运行时都必须是本地文件，必须在打包前完成商业分发、离线使用和训练数据授权审查。
- 禁止运行时下载、云端推理、远程许可以及自动更新。

模型资产到位后，应在本文件登记：模型名称、版本、来源、模型许可证、tokenizer 许可证、训练数据授权、CPU runtime 许可证、SHA-256 和打包路径。

## 候选资源审查记录

| 资源 | 状态 | 结论 |
|---|---|---|
| `zhangyvjing/espejo-redact-v3-12l-int8`（Espejo v3 INT8 ONNX PII/NER） | 已下载到 `research/models/espejo-redact-v3-12l-int8/`，仅用于本地功能验证 | 模型说明明确写有「License 未定稿；推理代码按现状提供用于评估」。在获得明确商业分发、离线使用授权前，不得纳入发行包。 |

Espejo 本地包包含 `model.int8.onnx`、`tokenizer.json`、`remapper.json`、`runtime_config.json`、`calibration.int8.json`、`backbone-config.json`、`metrics.json`，并已通过安装脚本 SHA-256 校验：

- `model.int8.onnx`: `4d75f91048a027f7162c62d897cce8b430576d27281115c5a0d5ce53a669a2c8`
- `tokenizer.json`: `6040ba36e3e2f7b2fa6ae076b69d024a08666bea4c345105a32e542900fcc7e7`
- `remapper.json`: `816537b878528d9e6cb97676a2dfe4faa02902f7765a0b10a0bf3e60e9ad1bbb`
- `runtime_config.json`: `85678326f9c17acdc979a6cdca46b2e4e8b168b014d3d86a37a49ab4bffae714`

本地 ONNX Runtime 使用 `libonnxruntime.1.32.0.dylib`，随包附带 MIT `LICENSE` 与 `ThirdPartyNotices.txt`；模型许可证仍未闭合，因此模型目录被 `.gitignore` 排除，不能视为发行资产。
