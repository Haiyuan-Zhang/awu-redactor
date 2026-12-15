# M1_PLAN —— OOXML Core 实施与进度

> 阶段：**M1（OOXML Core）**｜更新：2026-12-15
> 交付目标：纯 Rust Office 包处理库（ZIP 读写、XML 解析、Relationship、Content Types、部件注册、完整性验证）。

---

## 1. 已交付：`crates/ooxml-core`（978 行，11 测试全绿）

| 能力 | 文件 | 状态 | 验证 |
|---|---|---|---|
| ZIP 包读取 + 资源限制（条目数/解压量/压缩比，防 zip 炸弹） | `package.rs` | ✅ | `open_reads_parts_and_hashes` |
| 路径穿越条目拒绝（绝对路径/`..`/反斜杠） | `package.rs:validate_entry_name` | ✅ | `open_rejects_path_traversal_entry` |
| part 字节读取 + SHA-256 基线（字节保持度量用） | `package.rs:part_hashes` | ✅ | `open_reads_parts_and_hashes` |
| `[Content_Types].xml` 解析（Default/Override 解析，命名空间兼容） | `content_types.rs` | ✅ | `content_types_resolves_overrides_and_defaults` |
| `.rels` 解析与相对目标解析（含 `../`、外部 TargetMode） | `rels.rs` | ✅ | `rels_resolve_targets_relative_to_owning_part` |
| 结构完整性验证（控制 part、主 part content type、rel 目标存在、XML 合法性） | `validation.rs` | ✅ | `validation_passes_for_minimal_docx` 等 |
| **字节保持写回**：未修改条目 `raw_copy_file` 原样复制，仅替换改动 part | `rewrite.rs` | ✅ | `rewrite_replaces_only_target_part_and_preserves_bytes` |
| 原子落盘（tempfile + persist）+ 目标已存在拒绝（原文件保护） | `rewrite.rs` | ✅ | `rewrite_refuses_existing_target` |
| 写前结构校验 + 变更冲突拒绝（缺失 part/删除必需 part） | `rewrite.rs` | ✅ | `rewrite_refuses_*` 两例 |

测试：`crates/ooxml-core/tests/package.rs`（11 项，含损坏 XML、缺失 rel 目标、路径穿越等反例）。

---

## 2. 构建与测试

```bash
# 本机沙箱 ~/.cargo 只读，需把 registry 指到可写 CARGO_HOME（一次性）：
mkdir -p /tmp/cargo-home/registry
ln -sfn ~/.cargo/registry/cache /tmp/cargo-home/registry/cache
ln -sfn ~/.cargo/registry/index /tmp/cargo-home/registry/index
mkdir -p /tmp/cargo-home/registry/src

CARGO_HOME=/tmp/cargo-home cargo test --offline
```

正常开发机直接 `cargo test --offline` 即可（依赖已锁定 `Cargo.lock`，需提交）。

---

## 3. 依赖实测版本（已锁）

| 依赖 | 版本 | 用途 |
|---|---|---|
| `zip` | 2.2.0 | ZIP 读写、`raw_copy_file` 字节保持复制 |
| `roxmltree` | 0.20.0 | 只读 XML 解析（ContentTypes/Rels/校验） |
| `thiserror` | 2.0.21 | 错误类型 |
| `sha2` | 0.10.8 | part 字节基线 |
| `tempfile` | 3.27.0 | 原子写回 |

与 `docs/RUST_DEPENDENCY_PLAN.md` 一致；`Cargo.lock` 已生成，**必须随仓库提交**。

---

## 4. M1 剩余任务

- [x] **部件注册表（part registry）**：`registry.rs` —— `OfficeFormat` 检测、`FormatProfile`（主 part/控制 part/文本承载 part 模式）、`text_parts` 覆盖清单、`known_unsupported_carriers`（`INCOMPLETE` 触发源）。
- [x] UTF-16 XML part 兼容：`xml_text.rs` 统一解码（UTF-8/UTF-8 BOM/UTF-16LE/UTF-16BE），接入 ContentTypes/Rels/验证。
- [x] xlsx/pptx 最小包集成测试：`tests/registry.rs` 5 项（格式检测、文本清单、unsupported 载体、UTF-16、xlsx/pptx 校验）。
- [x] `cargo clippy --offline --all-targets` 清零告警。
- [x] 真实语料回归（`tests/office/` 语料集已在 M2 补齐 100 份正常语料 + 20 份边界语料）。

**测试总计：16 项全绿**（`tests/package.rs` 11 + `tests/registry.rs` 5）。

---

## 5. 下一步（M2：文本映射与三格式引擎）

1. [x] `text-mapping-engine` 基础层：`TextOffsetMap`（UTF-8 字节偏移、分区 span、stable_id）、char↔byte 换算、跨 span 替换规划、`NodePath`；详见 `docs/M2_PLAN.md`。
2. [ ] `docx-engine`：run 级提取 + 跨 Run 切分写回。
3. [ ] `xlsx-engine`：cell/SharedStrings。
4. [ ] `pptx-engine`：run 级提取（规避上游重复 span 缺陷）。
