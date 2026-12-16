# RUST_DEPENDENCY_PLAN —— 依赖与模块设计（M0 / T7）

> 状态：**初稿（2026-12-15）**｜证据格式：`ref/<仓库>/<路径>:<行号>`
> 目标：确定 M1 起的 Rust 依赖选型、离线构建方案、crate 划分与准入规则；并闭合 M0 出口决策点「XPath 是否必要」。

---

## 1. 依赖选型（M1 引擎层）

| 依赖 | 决策 | 用途 | 依据 |
|---|---|---|---|
| `zip` 2.x | **必选** | OOXML 包读写、**原始条目 raw copy** | 上游 `oxml` 依赖 `zip`（`ref/Foldly/crates/oxml/Cargo.toml:7`）；raw copy 写回模式（`ref/Foldly/crates/oxml/src/archive.rs:270-271`） |
| `quick-xml` 0.37+ | **必选** | XML 流式读写、跨 Run 文本节点改写 | 上游 `oxml/Cargo.toml:8` |
| `roxmltree` | **可选** | 只读校验/结构查询（不建全量 DOM） | 上游 `oxml/Cargo.toml:9`；design.md 3.1「只读阶段快速解析」原则 |
| `regex` 1.x | **必选** | 规则识别、find/replace | 上游 `handler-common/Cargo.toml:10`；M1 掩码/规则层 |
| `serde` + `serde_json` | **必选** | 报告、配置、TextOffsetMap 序列化 | 上游通用 |
| `thiserror` | **必选** | 错误类型 | 上游 `oxml/Cargo.toml:11` |
| `sha2` | **必选** | 未修改部件字节保持校验（前后 SHA-256 对比） | `docs/OOXML_MODULE_DESIGN.md` 第 5.2 节指标 |
| `tempfile` | **必选** | 原子写回（tempfile + persist） | 上游 `oxml/Cargo.toml:14`；`archive.rs:284-287` |
| `clap` | **M3 引入** | CLI 参数 | M3 交付 CLI；上游 `Cargo.toml` workspace 亦用 clap |
| `cfb` | **M2.5 已引入** | CFB/OLE2 只读解包 | 纯 Rust、MIT、离线缓存可用 |
| `ort` | **M3 已引入** | 本地 ONNX Runtime 动态加载与 CPU 推理 | `load-dynamic`，运行时库本地随模型目录提供 |
| `tokenizers` | **M3 已引入** | Espejo tokenizer.json 解码、offset、词表重映射 | 纯 Rust tokenization，离线加载本地 JSON |
| `rayon` | **可选** | 批量文件并行处理 | 暂缓；M3 批量实测性能后再定 |
| `encoding_rs` | **V1 后** | 非 UTF-8 XML/旧格式编码 | OOXML 主体为 UTF-8；暂不需要 |
| **`sxd-xpath`** | **不采用** | — | 见第 3 节决策记录 |

## 2. 后续里程碑依赖（本次不引入）

| 依赖 | 里程碑 | 说明 |
|---|---|---|
| ONNX Runtime 动态库 | **M3 本地资产** | 中文 NER CPU 推理；必须本地随包或显式本地加载，禁止运行时下载。当前使用 `ort` 的 `load-dynamic` 接口 |
| `eframe`/`egui` | M4 | 桌面 GUI |
| `tokio` / `axum` / HTTP 类 | **永不引入** | 与完全离线约束冲突（Foldly 的 Watch/服务端依赖，明确排除） |
| `lopdf` / `hayro` / `office_oxide` | **不引入** | PDF/旧格式转换不在 V1 范围（`office_oxide` 仅用于上游 `officecli` 旧格式转换：`ref/Foldly/crates/officecli/src/commands/convert.rs`） |

---

## 3. 决策记录：不采用 XPath（闭合 M0 出口决策点 4）

**结论：V1 不引入 `sxd-xpath`，自研路径解析器。**

证据：
1. OfficeCLI 的定位机制是自定义 1-based 路径 + 数组下标转换（`ref/OfficeCLI/src/officecli/Core/PathIndex.cs:21-27`），不是标准 XPath。
2. Foldly 的 `TextOffsetMap` 直接携带路径字符串（`/body/p[3]/r[1]`）与稳定 ID（`ref/Foldly/crates/handler-common/src/text_map.rs:34-48`），也未使用 XPath。
3. 我方需求是「逻辑偏移 → run/cell 路径 → 精确字节改写」，XPath 表达能力用不上，反而引入命名空间复杂度与额外依赖。

替代方案：`text-mapping-engine` 内实现 `NodePath` 解析（段名 + 1-based 序号），与 `TextSegment.node_path` 双向校验。

---

## 4. crate 划分与依赖方向（M1 起）

```
apps/redactor-cli ──► redactor-pipeline ──► redactor-recognition
        │                    │                      │
        │                    ├──► office-engine ──► docx-engine ─┐
        │                    │                  ├──► xlsx-engine ┤──► ooxml-core (zip/quick-xml)
        │                    │                  ├──► pptx-engine ┘
        │                    │                  └──► legacy-engine ─► cfb
        │                    └──► text-mapping-engine (regex)
        └──► redactor-security / redactor-config
```

规则：
- `ooxml-core` 不依赖任何 `*-engine`；`text-mapping-engine` 不依赖 XML 层（只处理 `TextOffsetMap`）。
- 识别层（regex/NER）**只看 `full_text`**，不感知 XML。
- 所有 crate 通过 `OfficeDocument` trait 交互（`docs/OOXML_MODULE_DESIGN.md` 第 7 节）。

---

## 5. 离线构建方案（硬性要求）

1. `Cargo.lock` **必须提交**（注意：上游 Foldly 未提交 lock——`ref/Foldly` 根目录无 `Cargo.lock`，我方不能照抄该习惯）。
2. 构建机联网一次执行 `cargo vendor vendor/`，生成 `.cargo/config.toml` 指向本地 vendor；此后**断网可构建**。
3. CI/测试环境验证：`cargo build --offline`、`cargo test --offline` 全通过；网络隔离测试（拔网/禁代理）列为 M5 验收。
4. 依赖准入规则：
   - 许可证仅限 MIT / Apache-2.0 / BSD / ISC 类（无 copyleft）；用 `cargo-deny` 配置 `licenses` 白名单；
   - 禁止 `build.rs` 下载、禁止运行时网络特性（`reqwest`/`hyper`/`tokio` 全量特性禁用）；
   - 每个新依赖必须写入 `RUST_DEPENDENCY_PLAN.md` 并跑离线构建验证；
   - 依赖树定期 `cargo-deny check` + `cargo-audit`（离线漏洞库）。

---

## 6. 待办

- [ ] T8：测试计划与本表对齐（`sha2` 校验、离线测试、损坏文件测试）。
- [ ] M1 起：`cargo init` workspace + `cargo vendor` + `Cargo.lock` 提交。
- [x] M3：ONNX Runtime 选型（`ort` + 本地动态库）与 Espejo 模型加载 smoke 已完成；模型商业发行许可仍待闭合。
- [ ] 用 `cargo-license` 生成第三方许可证清单，回填 `docs/LICENSE_AUDIT.md` 第 6 节（当前为待核实状态）。
