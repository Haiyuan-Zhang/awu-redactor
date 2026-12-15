# M0 实施计划：OfficeCLI 源码移植审计

> 阶段定位：**纯研究阶段，不开始正式移植。**

> **需求变更（2026-12-15）**：Office 兼容早期格式 `doc/docx`、`xls/xlsx`。legacy 走转换式兼容，方案见 `docs/LEGACY_FORMAT_PLAN.md`；M1（OOXML Core）不受影响，新增 M2.5 Legacy 兼容层。

> **进度（2026-12-15）**
> - [x] T1 上游快照与基线 → `research/UPSTREAM_SNAPSHOT.md`
> - [x] T2 官方 OfficeCLI 架构分析 → `docs/OFFICECLI_FEATURE_MATRIX.md`（初稿）
> - [x] T3 Foldly（原 OfficeCli-rust）分析 → `docs/OFFICECLI_FEATURE_MATRIX.md`（初稿）
> - [x] T4 文本提取与偏移映射专题 → `docs/OOXML_MODULE_DESIGN.md`（初稿）
> - [x] T5 写回与完整性验证专题 → `docs/OOXML_MODULE_DESIGN.md`（初稿）
> - [x] T6 许可证审计 → `docs/LICENSE_AUDIT.md`（初稿）
> - [x] T7 依赖与模块设计 → `docs/RUST_DEPENDENCY_PLAN.md`（初稿）
> - [x] T8 测试计划与汇总 → `docs/OFFICE_ENGINE_TEST_PLAN.md` + `docs/OFFICE_ENGINE_PORTING_PLAN.md`（初稿）
>
> **M0 全部任务完成（初稿），待评审。**
> 规格来源：`design.md` 文末最终结论（技术路线 C：纯 Rust 原生移植）。
> 目标：把「把 OfficeCLI 的 Office 文档处理能力吸收成纯 Rust 原生模块」这件事的可行性、边界、许可证风险研究清楚，并把 M1 的模块边界和接口定死。

---

## 1. 为什么第一步是 M0

`design.md` 中存在两个 M0 定义，**以文末最终结论为准**：

| 位置 | M0 定义 | 状态 |
|---|---|---|
| 第 14 节 | 项目初始化 + 技术验证（建 Workspace、ONNX 实验、断网验证） | 已作废 |
| 文末最终结论 | **源码研究和技术选型**，先做「源码移植审计」 | **现行** |

文末明确要求：「不要立即让 Codex 开始写 Office 引擎，而是先让它研究两个仓库」，并把技术路线从「Rust 主程序 + OfficeCLI 外部二进制」改为 **纯 Rust 原生移植**（不依赖外部进程、不依赖 .NET 运行时）。

---

## 2. 目标与边界

### 2.1 目标

用**可核查的证据**回答：

1. 纯 Rust 原生实现 DOCX/XLSX/PPTX 处理能力是否可行？
2. 哪些模块值得移植、哪些参考后重写、哪些自行实现？
3. 许可证是否干净、合规义务是什么？
4. `TextOffsetMap` 跨 Run 文本定位如何设计？
5. M1 的模块划分、接口、依赖选型、测试范围分别是什么？

### 2.2 明确不做

- 不复制整个 OfficeCLI，不做命令级兼容。
- 不引入外部 OfficeCLI 二进制或进程，不引入 .NET 运行时。
- 不依赖联网模型或在线服务。
- **不开始正式移植**（不建 `crates/` 下的引擎代码）。
- 不开发 GUI。

### 2.3 允许的最小工程动作

- 建 `docs/`、`research/` 目录，写研究文档。
- 记录上游 commit SHA。
- 一次性验证性 spike 代码放 `spikes/`，不进 `crates/`，**需用户批准后**才写（见第 8 节）。

---

## 3. 前置条件

| # | 条件 | 状态 |
|---|---|---|
| 1 | 上游源码就位：`ref/OfficeCLI`（iOfficeAI/OfficeCLI）、`ref/OfficeCli-rust`（RainLib/OfficeCli-rust） | **由用户手动 clone** |
| 2 | 快照固定：记录两仓库 URL、commit SHA、克隆日期 | 待 T1 |
| 3 | git 仓库初始化 | 已完成 |

上游地址：

- 官方：https://github.com/iOfficeAI/OfficeCLI
- Rust 参考实现：https://github.com/RainLib/OfficeCli-rust

> `ref/` 为只读参考副本，已列入 `.gitignore`，不纳入版本控制。

---

## 4. 任务分解（8 项，约 5.5 人日）

| # | 任务 | 关键动作 | 产出 |
|---|---|---|---|
| T1 | 上游快照与基线 | 记录两仓库 URL / commit SHA / 克隆日期；统计代码规模与语言构成；跑通各自最小 demo | `research/UPSTREAM_SNAPSHOT.md` |
| T2 | 官方 OfficeCLI 架构分析 | DOCX/XLSX/PPTX 处理分层；ZIP/OOXML 包处理；XML DOM / XPath / Relationship / Content Types | `docs/OFFICECLI_FEATURE_MATRIX.md`（前半） |
| T3 | Rust 参考实现分析 | 代码结构、成熟度、测试覆盖、与上游的功能对应关系；**默认不作为核心依赖** | `docs/OFFICECLI_FEATURE_MATRIX.md`（后半） |
| T4 | 文本提取与偏移映射专题 | 三种格式的文本提取路径；`TextOffsetMap`；跨 Run 映射；XLSX SharedStrings；PPTX Shape 文本定位 | `docs/OOXML_MODULE_DESIGN.md`（核心章节） |
| T5 | 写回与完整性验证专题 | 文本修改 → XML 保存机制；未修改部件字节保持；ZIP/XML 合法性校验 | `docs/OOXML_MODULE_DESIGN.md` |
| T6 | 许可证审计 | Apache-2.0 义务清单（版权声明、LICENSE、NOTICE、修改说明、商标）；RainLib 许可证；两仓库第三方依赖许可证；逐文件来源登记规则 | `docs/LICENSE_AUDIT.md` |
| T7 | 依赖与模块设计 | 逐个验证推荐依赖（`zip` / `quick-xml` / `roxmltree` / `sxd-xpath` 命名空间验证 / `encoding_rs` / `regex` / `serde` / `thiserror` / `sha2` / `tempfile` / `rayon`），标注离线可构建性；定稿 `OfficeDocument` 与 `TextOffsetMap` 接口 | `docs/RUST_DEPENDENCY_PLAN.md` + `docs/OOXML_MODULE_DESIGN.md` 接口章 |
| T8 | 测试计划与汇总 | 界定 V1 支持范围（哪些部件处理、哪些标 `INCOMPLETE`）；测试语料采集方案（目标约 100 份，含修订记录 Word、复杂 Excel、含文本框 PPT）；三指标基线 | `docs/OFFICE_ENGINE_TEST_PLAN.md` + `docs/OFFICE_ENGINE_PORTING_PLAN.md` |

**汇总文档 `docs/OFFICE_ENGINE_PORTING_PLAN.md` 必须包含**：每个模块的判定表——`移植` / `参考后重写` / `自行实现`，并给出理由与预估工作量。

---

## 5. 交付物

```
docs/
├── M0_PLAN.md                       # 本文件
├── OFFICE_ENGINE_PORTING_PLAN.md    # 主文档：移植范围、判定表、工作量、风险
├── OFFICECLI_FEATURE_MATRIX.md      # 上游功能 × 我方需求 × 处置方式
├── OOXML_MODULE_DESIGN.md           # 模块划分、TextOffsetMap、接口草案
├── LICENSE_AUDIT.md                 # 许可证合规与来源登记规则
├── RUST_DEPENDENCY_PLAN.md          # 依赖选型、离线构建可行性
└── OFFICE_ENGINE_TEST_PLAN.md       # V1 支持范围、语料、验收指标
research/
└── UPSTREAM_SNAPSHOT.md             # 两仓库 URL / SHA / 日期 / 规模
```

---

## 6. 验收标准（缺一不可）

1. 6 份文档齐全，且每条结论**标注证据来源**：`ref/<仓库>/<文件路径>:<行号>`，或可复现的实验记录。
2. 存在一张完整的**模块判定表**，覆盖上游移植矩阵的全部能力类别（OOXML 包处理、XML DOM 与 XPath、文本提取、文本偏移映射、文档修改与保存、文档结构验证、Office 渲染、Excel 公式计算、MCP/Agent/Skill），每类给出处置方式。
3. `TextOffsetMap` 跨 Run 设计能解释完整链路：
   `Run1「中国人民」+ Run2「银行」` → 逻辑文本「中国人民银行」→ 识别 0..18 → 定位回两个 Run → 替换为 `Z*银行`。
4. 许可证审计给出**可执行**的合规清单，且对 RainLib 仓库的许可证结论有明确证据。
5. 依赖计划中每个依赖标注：用途、许可证、是否可离线 vendored。
6. 测试计划明确写出 **V1 支持范围**与**不支持内容的 `INCOMPLETE` 标记规则**；不允许用「100%」含糊覆盖未界定范围。
7. 文档中无「外部 OfficeCLI 进程」「.NET 运行时」「联网模型」方案残留。

---

## 7. 风险与应对

| 风险 | 应对 |
|---|---|
| 上游源码未就位 | 用户手动 clone 到 `ref/`；未就位前 T1 无法开始 |
| RainLib 版本质量不明 | T3 只做参考评估，不预设采用；是否采用列为出口决策点 |
| 研究结论不可验证、变成「读后感」 | 强制要求文件路径 + 行号级证据；争议点用最小 spike 佐证 |
| 范围膨胀到「复刻 OfficeCLI」 | 遵循原则：只追求内容覆盖率、脱敏准确性、格式保留率、文件完整性，不追求功能数量 |
| 许可证污染 | 每个移植文件登记来源与许可证；优先「参考后重写」而非直接复制 |
| 指标写成空洞的 100% | 必须先界定 V1 支持范围；范围外的必须检测并标 `INCOMPLETE` |

---

## 8. 可选加分项（需用户批准，默认不做）

早期 M0 曾要求「验证跨 Run 文本映射可行」，但最终版要求「只研究」。折中方案：做两个**限时一次性 spike**（放 `spikes/`，不进 `crates/`，M1 前可删），约 0.5 人日：

- **spike-A**：用 `zip` + `quick-xml` 读一份含跨 Run 文本的 DOCX，打印逻辑文本与 Run 映射。
- **spike-B**：改写一个跨 Run 实体后保存，校验未修改部件字节一致。

作用：把「可行」从推断变成证据。

---

## 9. M0 出口决策点（必须给出结论）

1. **模块边界**：哪些移植、哪些参考后重写、哪些自行实现。
2. **是否依赖 RainLib 版本**（默认否）。
3. **`TextOffsetMap` 与 `OfficeDocument` 接口定稿**（M1 直接照此实现）。
4. **XPath 是否必要**（`sxd-xpath` 命名空间验证结论）。
5. **V1 支持范围清单**（进入 M1 后不可随意扩张）。

---

## 10. 给 Codex 的第一条指令

> 请对 Offline Redactor 项目进行 OfficeCLI 源码移植可行性研究。
>
> 研究对象：
> 1. https://github.com/iOfficeAI/OfficeCLI
> 2. https://github.com/RainLib/OfficeCli-rust
>
> 目标：将 Offline Redactor 所需的 Office 文档处理能力整合为纯 Rust 原生模块，不依赖外部 OfficeCLI 进程，不依赖 .NET 运行时。
>
> **本阶段只进行研究，不开始正式移植。**
>
> 重点分析：官方 DOCX/XLSX/PPTX 处理架构；ZIP/OOXML 包处理；XML DOM / XPath / Relationship / Content Types；三种格式的文本提取；TextOffsetMap 与跨 Run 文本定位；文本修改及 XML 保存；文档完整性验证；社区 Rust 版本的代码结构、成熟度与许可证；Apache-2.0 移植合规要求；哪些模块值得移植、哪些应重新实现。
>
> 输出：`docs/OFFICE_ENGINE_PORTING_PLAN.md`、`docs/OFFICECLI_FEATURE_MATRIX.md`、`docs/OOXML_MODULE_DESIGN.md`、`docs/LICENSE_AUDIT.md`、`docs/RUST_DEPENDENCY_PLAN.md`、`docs/OFFICE_ENGINE_TEST_PLAN.md`。
>
> 补充约束：
> 1. 每条结论标注证据：`ref/<仓库>/<文件路径>:<行号>`。
> 2. 先固定两个仓库的 commit SHA 并写入 `research/UPSTREAM_SNAPSHOT.md`。
> 3. 不要复制整个 OfficeCLI；不要引入外部 OfficeCLI 二进制；不要引入 .NET 运行时；不要依赖联网模型或在线服务；不要为了兼容 OfficeCLI 命令而保留不需要的功能。

---

## 11. M0 完成后

按 `design.md` 的新开发路线进入 **M1：OOXML Core**（ZIP 包读写、XML 解析、Relationship 管理、Content Types、XML 部件注册、完整性验证），交付纯 Rust Office 包处理库。

里程碑顺序：M0 → M1 → M2 → M3 → M4 → M5，**不跳阶段**；不得把未完成功能静默标记为已完成。
