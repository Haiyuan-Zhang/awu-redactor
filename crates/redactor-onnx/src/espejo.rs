use std::ops::Range;
use std::path::Path;
use std::sync::Mutex;

use ort::session::Session;
use ort::value::Tensor;
use redactor_core::EntityMatch;
use redactor_recognition::{NerProvider, RecognitionError};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokenizers::Tokenizer;

use crate::bio::{bio_decode, BioToken};

#[derive(Debug, thiserror::Error)]
pub enum EspejoProviderError {
    #[error("Espejo asset error: {0}")]
    Asset(String),
    #[error("Espejo tokenizer error: {0}")]
    Tokenizer(String),
    #[error("Espejo ONNX inference error: {0}")]
    Inference(String),
}

#[derive(Debug, Deserialize)]
struct RuntimeConfig {
    tags: Vec<String>,
    o_logit_bias: f32,
    min_score: f32,
    max_len: usize,
    overlap: usize,
    model_sha256: String,
}

#[derive(Debug, Deserialize)]
struct RemapperState {
    kept_old_ids: Vec<u32>,
    orig_vocab_size: usize,
    new_unk_id: usize,
}

struct Remapper {
    lut: Vec<i64>,
    orig_vocab_size: usize,
    new_unk_id: i64,
    orig_unk_id: u32,
}

impl Remapper {
    fn from_state(state: RemapperState) -> Result<Self, EspejoProviderError> {
        let orig_unk_id = state
            .kept_old_ids
            .get(state.new_unk_id)
            .copied()
            .ok_or_else(|| EspejoProviderError::Asset("invalid new_unk_id".to_string()))?;
        let mut lut = vec![state.new_unk_id as i64; state.orig_vocab_size];
        for (new_id, old_id) in state.kept_old_ids.iter().enumerate() {
            if (*old_id as usize) < state.orig_vocab_size {
                lut[*old_id as usize] = new_id as i64;
            }
        }
        Ok(Self {
            lut,
            orig_vocab_size: state.orig_vocab_size,
            new_unk_id: state.new_unk_id as i64,
            orig_unk_id,
        })
    }
}

pub struct EspejoNerProvider {
    tokenizer: Tokenizer,
    session: Mutex<Session>,
    remapper: Remapper,
    tags: Vec<String>,
    cls_id: i64,
    sep_id: i64,
    o_logit_bias: f32,
    min_score: f32,
    max_len: usize,
    overlap: usize,
}

impl EspejoNerProvider {
    pub fn from_bundle(directory: &Path) -> Result<Self, EspejoProviderError> {
        let model_path = directory.join("model.int8.onnx");
        let tokenizer_path = directory.join("tokenizer.json");
        let remapper_path = directory.join("remapper.json");
        let runtime_path = directory.join("runtime_config.json");
        for path in [&model_path, &tokenizer_path, &remapper_path, &runtime_path] {
            if !path.is_file() {
                return Err(EspejoProviderError::Asset(format!(
                    "missing {}",
                    path.display()
                )));
            }
        }

        let runtime_config: RuntimeConfig = read_json(&runtime_path)?;
        let model_sha = sha256_file(&model_path)?;
        if model_sha != runtime_config.model_sha256 {
            return Err(EspejoProviderError::Asset(
                "runtime_config model SHA-256 mismatch".to_string(),
            ));
        }
        let remapper_state: RemapperState = read_json(&remapper_path)?;
        let remapper = Remapper::from_state(remapper_state)?;
        let tokenizer = load_tokenizer_compat(&tokenizer_path)?;
        let runtime_path = find_runtime(directory)?;
        let environment = ort::init_from(&runtime_path)
            .map_err(|error| EspejoProviderError::Inference(error.to_string()))?
            .build()
            .map_err(|error| EspejoProviderError::Inference(error.to_string()))?;
        let session = Session::builder(&environment)
            .map_err(|error| EspejoProviderError::Inference(error.to_string()))?
            .commit_from_file(&model_path)
            .map_err(|error| EspejoProviderError::Inference(error.to_string()))?;

        let cls_raw = tokenizer.token_to_id("<s>").unwrap_or(0);
        let sep_raw = tokenizer.token_to_id("</s>").unwrap_or(2);
        let cls_id = remapper.lut.get(cls_raw as usize).copied().unwrap_or(0);
        let sep_id = remapper.lut.get(sep_raw as usize).copied().unwrap_or(2);

        Ok(Self {
            tokenizer,
            session: Mutex::new(session),
            remapper,
            tags: runtime_config.tags,
            cls_id,
            sep_id,
            o_logit_bias: runtime_config.o_logit_bias,
            min_score: runtime_config.min_score,
            max_len: runtime_config.max_len,
            overlap: runtime_config.overlap,
        })
    }

    fn encode_zero_unk(&self, text: &str) -> Result<Vec<(i64, Range<usize>)>, EspejoProviderError> {
        let encoding = self
            .tokenizer
            .encode(text, false)
            .map_err(|error| EspejoProviderError::Tokenizer(error.to_string()))?;
        let mut out = Vec::new();
        for (token_id, (start, end)) in encoding
            .get_ids()
            .iter()
            .copied()
            .zip(encoding.get_offsets().iter().cloned())
        {
            let range = start..end;
            if (token_id as usize) < self.remapper.orig_vocab_size {
                let mapped = self.remapper.lut[token_id as usize];
                if mapped != self.remapper.new_unk_id || token_id == self.remapper.orig_unk_id {
                    out.push((mapped, range));
                    continue;
                }
                let token_text = &text[range.clone()];
                for (char_start, ch) in token_text.char_indices() {
                    let byte_start = start + char_start;
                    let byte_end = byte_start + ch.len_utf8();
                    let mut buffer = [0_u8; 4];
                    let sub_text = ch.encode_utf8(&mut buffer);
                    let sub = self
                        .tokenizer
                        .encode(&*sub_text, false)
                        .map_err(|error| EspejoProviderError::Tokenizer(error.to_string()))?;
                    let mut pushed = false;
                    for sub_id in sub.get_ids().iter().copied() {
                        if (sub_id as usize) < self.remapper.orig_vocab_size {
                            let mapped = self.remapper.lut[sub_id as usize];
                            if mapped != self.remapper.new_unk_id {
                                out.push((mapped, byte_start..byte_end));
                                pushed = true;
                            }
                        }
                    }
                    if !pushed {
                        out.push((self.remapper.new_unk_id, byte_start..byte_end));
                    }
                }
            } else {
                out.push((self.remapper.new_unk_id, range));
            }
        }
        Ok(out)
    }

    fn detect_windows(&self, text: &str) -> Result<Vec<EntityMatch>, EspejoProviderError> {
        if text.is_empty() {
            return Ok(Vec::new());
        }
        let prefix = "[DOC] ";
        let prefixed = format!("{prefix}{text}");
        let shift = prefix.len();
        let encoded = self.encode_zero_unk(&prefixed)?;
        let prefix_encoded = self.encode_zero_unk(&prefixed[..shift])?;
        let prefix_len = prefix_encoded.len();
        let body = encoded
            .into_iter()
            .skip(prefix_len)
            .map(|(id, range)| {
                (
                    id,
                    range.start.saturating_sub(shift)..range.end.saturating_sub(shift),
                )
            })
            .collect::<Vec<_>>();
        if body.is_empty() {
            return Ok(Vec::new());
        }

        let budget = self.max_len.saturating_sub(2 + prefix_len).max(16);
        let windows = windows(&body, budget, self.overlap);
        let mut matches = Vec::new();
        for window in windows {
            let ids = window.iter().map(|(id, _)| *id).collect::<Vec<_>>();
            let offsets = window
                .iter()
                .map(|(_, range)| range.clone())
                .collect::<Vec<_>>();
            let mut input = Vec::with_capacity(2 + prefix_len + ids.len());
            input.push(self.cls_id);
            input.extend(prefix_encoded.iter().map(|(id, _)| *id));
            input.extend(ids.iter().copied());
            input.push(self.sep_id);
            let attention = vec![1_i64; input.len()];
            let input_tensor = Tensor::from_array(([1, input.len()], input.into_boxed_slice()))
                .map_err(|error: ort::Error| EspejoProviderError::Inference(error.to_string()))?;
            let attention_tensor =
                Tensor::from_array(([1, attention.len()], attention.into_boxed_slice())).map_err(
                    |error: ort::Error| EspejoProviderError::Inference(error.to_string()),
                )?;
            let mut session = self
                .session
                .lock()
                .map_err(|_| EspejoProviderError::Inference("session lock poisoned".to_string()))?;
            let outputs = session
                .run(ort::inputs![
                    "input_ids" => input_tensor,
                    "attention_mask" => attention_tensor
                ])
                .map_err(|error| EspejoProviderError::Inference(error.to_string()))?;
            let (_, logits) = outputs[0]
                .try_extract_tensor::<f32>()
                .map_err(|error| EspejoProviderError::Inference(error.to_string()))?;
            let logits = logits.to_vec();
            let body_start = 1 + prefix_len;
            let body_end = body_start + ids.len();
            if body_end * self.tags.len() > logits.len() {
                return Err(EspejoProviderError::Inference(
                    "logits shape does not match token window".to_string(),
                ));
            }
            let body_logits = &logits[body_start * self.tags.len()..body_end * self.tags.len()];
            let labels = decode_viterbi(
                body_logits,
                ids.len(),
                &self.tags,
                self.o_logit_bias,
                self.min_score,
            );
            let tokens = offsets
                .into_iter()
                .map(|range| BioToken {
                    text: text[range.clone()].to_string(),
                    start: range.start,
                    end: range.end,
                })
                .collect::<Vec<_>>();
            matches.extend(bio_decode(&tokens, &labels));
        }
        Ok(matches)
    }
}

fn load_tokenizer_compat(path: &Path) -> Result<Tokenizer, EspejoProviderError> {
    if let Ok(tokenizer) = Tokenizer::from_file(path) {
        return Ok(tokenizer);
    }
    let mut value: serde_json::Value = read_json(path)?;
    downgrade_metaspace(&mut value);
    serde_json::from_value(value).map_err(|error| EspejoProviderError::Tokenizer(error.to_string()))
}

fn downgrade_metaspace(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            if map.get("type").and_then(|value| value.as_str()) == Some("Metaspace") {
                if let Some(prepend_scheme) = map.remove("prepend_scheme") {
                    let add_prefix_space = prepend_scheme.as_str() != Some("never");
                    map.insert(
                        "add_prefix_space".to_string(),
                        serde_json::Value::Bool(add_prefix_space),
                    );
                }
                map.remove("split");
            }
            for child in map.values_mut() {
                downgrade_metaspace(child);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                downgrade_metaspace(item);
            }
        }
        _ => {}
    }
}

impl NerProvider for EspejoNerProvider {
    fn name(&self) -> &'static str {
        "espejo-onnx"
    }

    fn is_available(&self) -> bool {
        true
    }

    fn recognize(&self, text: &str) -> Result<Vec<EntityMatch>, RecognitionError> {
        self.detect_windows(text)
            .map_err(|error| RecognitionError::Inference(error.to_string()))
    }
}

fn windows(
    tokens: &[(i64, Range<usize>)],
    max_content: usize,
    overlap: usize,
) -> Vec<Vec<(i64, Range<usize>)>> {
    if tokens.len() <= max_content {
        return vec![tokens.to_vec()];
    }
    let stride = max_content.saturating_sub(overlap).max(1);
    let mut out = Vec::new();
    let mut start = 0;
    while start < tokens.len() {
        let end = (start + max_content).min(tokens.len());
        out.push(tokens[start..end].to_vec());
        if end == tokens.len() {
            break;
        }
        start += stride;
    }
    out
}

fn decode_viterbi(
    logits: &[f32],
    token_count: usize,
    tags: &[String],
    o_logit_bias: f32,
    min_score: f32,
) -> Vec<String> {
    let tag_count = tags.len();
    if tag_count == 0 || token_count == 0 {
        return Vec::new();
    }
    let mut previous = vec![f32::NEG_INFINITY; tag_count];
    let mut back = vec![vec![0usize; tag_count]; token_count];
    for tag in 0..tag_count {
        if tag_prefix(&tags[tag]) != "I" && tag_prefix(&tags[tag]) != "E" {
            previous[tag] = biased_score(logits, 0, tag, tag_count, o_logit_bias);
        }
    }
    for (token, back_row) in back.iter_mut().enumerate().skip(1) {
        let mut current = vec![f32::NEG_INFINITY; tag_count];
        for next in 0..tag_count {
            for prev in 0..tag_count {
                if previous[prev].is_finite()
                    && transition_allowed(&tags[prev], &tags[next])
                    && previous[prev] + biased_score(logits, token, next, tag_count, o_logit_bias)
                        > current[next]
                {
                    current[next] =
                        previous[prev] + biased_score(logits, token, next, tag_count, o_logit_bias);
                    back_row[next] = prev;
                }
            }
        }
        previous = current;
    }
    let mut path = vec![0usize; token_count];
    let mut best = previous
        .iter()
        .enumerate()
        .max_by(|left, right| left.1.total_cmp(right.1))
        .map(|(index, _)| index)
        .unwrap_or(0);
    path[token_count - 1] = best;
    for token in (1..token_count).rev() {
        best = back[token][best];
        path[token - 1] = best;
    }
    path.into_iter()
        .enumerate()
        .map(|(token, tag)| {
            let confidence = softmax_confidence(logits, token, tag, tag_count, o_logit_bias);
            if tag != 0 && confidence < min_score {
                tags[0].clone()
            } else {
                tags[tag].clone()
            }
        })
        .collect()
}

fn biased_score(logits: &[f32], token: usize, tag: usize, tag_count: usize, bias: f32) -> f32 {
    let mut value = logits[token * tag_count + tag];
    if tag == 0 {
        value += bias;
    }
    value
}

fn softmax_confidence(
    logits: &[f32],
    token: usize,
    selected: usize,
    tag_count: usize,
    bias: f32,
) -> f32 {
    let mut max = f32::NEG_INFINITY;
    for tag in 0..tag_count {
        max = max.max(biased_score(logits, token, tag, tag_count, bias));
    }
    let mut sum = 0.0;
    for tag in 0..tag_count {
        sum += (biased_score(logits, token, tag, tag_count, bias) - max).exp();
    }
    ((biased_score(logits, token, selected, tag_count, bias) - max).exp() / sum).clamp(0.0, 1.0)
}

fn transition_allowed(previous: &str, next: &str) -> bool {
    let (previous_prefix, previous_type) = split_tag(previous);
    let (next_prefix, next_type) = split_tag(next);
    match previous_prefix {
        "O" => matches!(next_prefix, "O" | "B" | "S"),
        "B" | "I" => {
            (matches!(next_prefix, "I" | "E") && previous_type == next_type)
                || (matches!(next_prefix, "O" | "B" | "S") && previous_prefix == "E")
        }
        "E" | "S" => matches!(next_prefix, "O" | "B" | "S"),
        _ => false,
    }
}

fn split_tag(tag: &str) -> (&str, &str) {
    if let Some((prefix, entity_type)) = tag.split_once('-') {
        (prefix, entity_type)
    } else {
        ("O", "O")
    }
}

fn tag_prefix(tag: &str) -> &str {
    split_tag(tag).0
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, EspejoProviderError> {
    let bytes = std::fs::read(path)
        .map_err(|error| EspejoProviderError::Asset(format!("{}: {error}", path.display())))?;
    serde_json::from_slice(&bytes)
        .map_err(|error| EspejoProviderError::Asset(format!("{}: {error}", path.display())))
}

fn sha256_file(path: &Path) -> Result<String, EspejoProviderError> {
    let bytes = std::fs::read(path)
        .map_err(|error| EspejoProviderError::Asset(format!("{}: {error}", path.display())))?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(format!("{:x}", hasher.finalize()))
}

fn find_runtime(directory: &Path) -> Result<std::path::PathBuf, EspejoProviderError> {
    for name in [
        "libonnxruntime.1.32.0.dylib",
        "libonnxruntime.dylib",
        "libonnxruntime.so",
        "onnxruntime.dll",
    ] {
        let direct = directory.join("runtime").join(name);
        if direct.is_file() {
            return Ok(direct);
        }
    }
    let runtime_dir = directory.join("runtime");
    if let Ok(entries) = std::fs::read_dir(runtime_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.starts_with("libonnxruntime") || name.starts_with("onnxruntime")
                })
            {
                return Ok(path);
            }
        }
    }
    Err(EspejoProviderError::Asset(
        "missing local ONNX Runtime library".to_string(),
    ))
}
