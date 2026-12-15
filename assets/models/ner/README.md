# Local Chinese NER Assets

M3 expects the following local-only assets before enabling `OnnxNerProvider`:

- `model.onnx`
- `tokenizer.json` or equivalent local tokenizer asset
- CPU ONNX Runtime library/package resource
- license records in `MODEL_LICENSES.md`

No model is bundled yet. The pipeline reports `INCOMPLETE` instead of downloading or calling a remote model.
