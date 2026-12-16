# Local Chinese NER Assets

M3 expects the following local-only assets before enabling `OnnxNerProvider`:

- `model.onnx`
- `tokenizer.json` or equivalent local tokenizer asset
- CPU ONNX Runtime library/package resource
- license records in `MODEL_LICENSES.md`

No model is bundled into the repository or release package. For local verification, pass `--model-dir research/models/espejo-redact-v3-12l-int8` to `redactor-cli`.

候选资源 `zhangyvjing/espejo-redact-v3-12l-int8` 尚未获得明确商业分发许可，因此本目录不放置其模型文件。
