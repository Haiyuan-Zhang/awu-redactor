# LICENSE_AUDIT —— 许可证审计（M0 / T6）

> 状态：**初稿（2026-12-15）**｜快照见 `research/UPSTREAM_SNAPSHOT.md`
> 证据格式：`ref/<仓库>/<路径>:<行号>`。本文档给出：两上游许可证事实、Apache-2.0 义务清单、移植合规策略、逐文件登记规则、第三方依赖盘点与风险。

---

## 1. 审计对象

| 对象 | 路径 | 许可证 | 证据 |
|---|---|---|---|
| OfficeCLI（C#） | `ref/OfficeCLI` @ `b7f745c` | **Apache-2.0** | `ref/OfficeCLI/LICENSE`；每文件 SPDX 头（如 `src/officecli/Core/PathIndex.cs:1-2`） |
| Foldly（Rust，原 OfficeCli-rust） | `ref/Foldly` @ `c4d062c` | **Apache-2.0** | `ref/Foldly/Cargo.toml:22`（`license = "Apache-2.0"`）；`ref/Foldly/LICENSE` |

**结论：两上游均为 Apache-2.0，路线 C（纯 Rust 移植/参考后重写）在许可证上可行**，但必须履行第 3 节义务。

---

## 2. 事实核查（逐项证据）

### 2.1 OfficeCLI

| 项 | 事实 | 证据 |
|---|---|---|
| 许可证文本 | Apache License 2.0 | `ref/OfficeCLI/LICENSE` |
| NOTICE | **存在且声明为 Apache-2.0 §4 要求保留**：「Redistributions of this work, with or without modification, must retain this notice」 | `ref/OfficeCLI/NOTICE:11-13` |
| 版权声明 | `Copyright 2026 OfficeCLI (https://OfficeCLI.AI)`，`Created and maintained by goworm.` | `ref/OfficeCLI/NOTICE:2-4` |
| 第三方组件 | 3 个，均为 MIT：`DocumentFormat.OpenXml 3.4.1`、`System.CommandLine 3.0.0-preview`、`.NET Runtime`（自包含发布捆绑） | `ref/OfficeCLI/THIRD-PARTY-NOTICES.txt:7,15,23` |
| 源码标注 | 每文件 SPDX 头 `SPDX-License-Identifier: Apache-2.0` | `ref/OfficeCLI/src/officecli/Core/PathIndex.cs:1-2` |

### 2.2 Foldly（原 OfficeCli-rust）

| 项 | 事实 | 证据 |
|---|---|---|
| 许可证文本 | Apache License 2.0 | `ref/Foldly/LICENSE` |
| 声明位置 | Workspace `license = "Apache-2.0"` | `ref/Foldly/Cargo.toml:22` |
| NOTICE | **无 NOTICE 文件**（根目录仅 `LICENSE`） | `ls ref/Foldly`（2026-12-15） |
| 源码标注 | **源文件无 SPDX 头**（如 `handler-common/src/text_map.rs:1` 直接 `use serde...`） | 抽样：`text_map.rs:1`、`oxml/src/archive.rs:1` |
| 版权归属线索 | LICENSE 附录仍写 `Copyright 2026 OfficeCli (https://OfficeCli.AI)`（沿用上游品牌） | `ref/Foldly/LICENSE:189-191` |
| 第三方依赖 | Workspace 直接依赖约 27 项（serde、quick-xml、roxmltree、zip、tokio、axum、office_oxide 等） | `ref/Foldly/Cargo.toml` `[workspace.dependencies]` |

---

## 3. Apache-2.0 义务清单（发行前逐项打勾）

- [ ] **LICENSE 副本**：发行包必须包含 Apache-2.0 许可证全文（`LICENSES/Apache-2.0.txt`）。
- [ ] **NOTICE 保留**：若我方复制/修改 OfficeCLI 代码，必须保留其 `NOTICE`（`ref/OfficeCLI/NOTICE:11-13` 明确要求）；Foldly 无 NOTICE，但其 LICENSE 附录版权声明（`ref/Foldly/LICENSE:189-191`）应在我方 NOTICE 中以「基于/参考」形式列出。
- [ ] **修改说明**：对被移植文件作显著标注（见第 5 节登记表）；Apache-2.0 §4(b) 要求在修改的文件中说明改动。
- [ ] **版权与商标声明保留**：不得移除上游版权头；不得以 OfficeCLI / Foldly 商标为我方背书（见第 7 节）。
- [ ] **第三方依赖许可证**：我方 Cargo 依赖的许可证清单必须随包提供（`LICENSES/THIRD-PARTY.md`，T7 用 `cargo-license` 生成后人工核对）。
- [ ] **不得暗示背书**：README/界面不得写「官方」「OfficeCLI 认证」等。

---

## 4. 移植方式 × 合规要求

| 方式 | 定义 | 许可证义务 | 我方策略 |
|---|---|---|---|
| **A. 直接移植** | 逐行/结构性复制上游代码（含 C# 译写为 Rust 的结构性照搬） | Apache-2.0 全部义务（LICENSE + NOTICE + 修改说明 + 版权头） | 尽量避免；确需时**逐文件登记**并保留 SPDX 头 |
| **B. 参考后重写** | 只参考公开接口/算法/数据结构，代码重新表达 | 通常不构成版权衍生，**但必须登记来源**（审计与诚信要求） | **默认策略**（`TextOffsetMap`、find/replace、raw copy 写回均属此类） |
| **C. 自研** | 依据 OOXML 公开标准独立实现 | 无上游义务 | 用于 XML 解析、掩码算法、NER 集成 |

> 原则（design.md）：**不复制整个 OfficeCLI**；优先 B/C。语言栈为 Rust，**不复制 C# 代码**，避免 .NET 依赖。

---

## 5. 逐文件来源登记规则（`docs/LICENSES.md`，M3 起随代码交付）

每个来源于上游的文件（A 或 B 类）登记一行：

| 字段 | 说明 | 示例 |
|---|---|---|
| 我方文件 | 仓库内路径 | `crates/text-mapping-engine/src/text_map.rs` |
| 上游来源 | 仓库 + commit + 路径 | `ref/Foldly @ c4d062c crates/handler-common/src/text_map.rs` |
| 移植方式 | A 直接移植 / B 参考后重写 | B |
| 改动说明 | 与上游差异 | 「偏移单位由 char 改为 UTF-8 字节；新增 node_text 范围」 |
| 上游许可证 | Apache-2.0 | — |
| 记录人/日期 | — | 2026-12-15 |

登记表初稿（M0 已知项）：

| 我方模块 | 上游来源 | 方式 | 说明 |
|---|---|---|---|
| `text-mapping-engine`（TextOffsetMap） | Foldly `handler-common/src/text_map.rs`、`docx/xlsx/pptx-handler/src/text_offset.rs` | B | 见 `docs/OOXML_MODULE_DESIGN.md` 第 9 节差异 |
| `ooxml-core`（写回器） | Foldly `oxml/src/archive.rs`（`StreamingOxmlRewriter`） | B | 吸收 raw copy 模式 |
| `office-engine`（接口） | Foldly `handler-common/src/document_handler.rs` + OfficeCLI `Core/IDocumentHandler.cs` | B | 三层架构参考 |
| find/replace 逻辑 | Foldly `handler-common/src/find_replace.rs` | B | 字符串级参考；跨 Run 写回自研 |

---

## 6. 第三方依赖盘点（T7 闭合，当前为待核实状态）

- **OfficeCLI 依赖**（`THIRD-PARTY-NOTICES.txt`）：DocumentFormat.OpenXml（MIT）、System.CommandLine（MIT）、.NET Runtime（MIT）。我方**不使用**这些（无 .NET），仅历史参考。
- **Foldly 直接依赖**（`ref/Foldly/Cargo.toml` `[workspace.dependencies]`）：serde、serde_json、thiserror、anyhow、clap、quick-xml、roxmltree、zip、lopdf、hayro、tokio、axum、tracing、tracing-subscriber、colored、tempfile、uuid、time、sha2、unicode-segmentation、office_oxide 等。
  - 其中 `axum`（HTTP）与 `tokio`（异步运行时）属**服务端/Watch 模式**，`office_oxide` 仅用于 `officecli` 的旧格式转换（`ref/Foldly/crates/officecli/src/commands/convert.rs`）——**均不进入我方引擎依赖**。
  - 各 crate 许可证**尚未逐项核实**：T7 用 `cargo-license`/`cargo-deny` 在 vendor 时生成清单，写入 `LICENSES/THIRD-PARTY.md`；任何 copyleft（GPL/AGPL/LGPL）依赖必须剔除或隔离。
- **我方 M2.5 新增依赖**：`cfb 0.14.0`（MIT，`~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cfb-0.14.0/LICENSE`），用于只读 CFB/OLE2 解包；转换器本身为自研文本级实现，不使用 `office_oxide` 或 LibreOffice。

---

## 7. 商标与命名风险

- `OfficeCLI`、`OfficeCLI.AI`、`goworm`、`Foldly` 均为上游品牌/名称；Apache-2.0 **不授予商标权**。
- 我方产品名 **Offline Redactor** 不得使用上游 logo、不得写「基于 OfficeCLI 官方」；可在 `LICENSES/THIRD-PARTY.md` 中性陈述「参考了以下开源项目的实现」。
- 我方 NOTICE 建议模板：

```
This product includes design references from:
  - OfficeCLI (https://github.com/iOfficeAI/OfficeCLI), Copyright 2026 OfficeCLI,
    licensed under Apache-2.0.
  - Foldly / OfficeCli-rust (https://github.com/RainLib/Foldly), licensed under Apache-2.0.
See LICENSES/ for full license texts and PORTING_REGISTRY.md for file-level records.
```

---

## 8. 结论与未决项

**结论**：
1. 两上游 Apache-2.0，合规风险可控；采用「参考后重写」为主策略后，义务集中在 **NOTICE 保留 + 来源登记 + 不用商标** 三点。
2. Foldly 无 NOTICE、源码无 SPDX 头 → 我方**主动补全**：移植/参考文件加 SPDX 头与来源注释，登记表不依赖上游标注。
3. 我方发行物必须包含：`LICENSES/Apache-2.0.txt`、`LICENSES/THIRD-PARTY.md`、`NOTICE`、`PORTING_REGISTRY.md`。

**未决项**：
- [ ] T7：Foldly 直接依赖逐项许可证核实（`cargo-license`），确认无 copyleft。
- [ ] T7：我方最终依赖清单（`RUST_DEPENDENCY_PLAN.md`）与许可证矩阵对齐。
- [ ] M3：`PORTING_REGISTRY.md` 随首批移植代码填写。
- [ ] 确认 Foldly `LICENSE:191` 的 OfficeCli 版权表述是否需在 NOTICE 中同时点名两个上游（建议：是）。
