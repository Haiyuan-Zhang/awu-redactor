# 设计离线脱敏方案

**User:** Anonymous  
**Created:** 12/15/2026 10:07:31  
**Updated:** 12/15/2026 10:17:11  
**Exported:** 12/15/2026 10:18:45  
**Link:** [https://chatgpt.com/c/6b20a0e2-ad48-83ea-9583-dcf957c43745](https://chatgpt.com/c/6b20a0e2-ad48-83ea-9583-dcf957c43745)  

## Response:
12/15/2026, 10:09:56 AM · gpt-6

> **Searched 7 websites**
>
> 
>
> Worked for 33s

# 离线批量文档脱敏软件：技术方案

我建议把这个项目设计成一个独立的、跨平台的 **AI 辅助文档脱敏引擎**，以 OfficeCLI 作为 Office 文档处理基础设施，在其上增加实体识别、脱敏规则引擎、文档结构保护和批量处理能力。

有一个非常重要的设计原则：

**不要把脱敏简单实现成 Office 文档中的字符串替换，而应该实现成一个能够理解文档结构、识别敏感实体、保留原始格式的文档处理系统。**

这样才能同时处理 Word、Excel、PowerPoint，以及后续可能加入的 PDF、扫描件和图片。

我建议采用以下架构：

## Offline Desensitization Engine

**桌面 GUI + CLI + 批量任务管理**

Windows / macOS / Linux

**统一脱敏任务引擎**

任务调度、文件扫描、并发、日志、错误恢复

**Office 文档适配器**

OfficeCLI / OOXML

**实体识别引擎**

规则 / NER / 本地模型

**脱敏规则引擎**

通配符、保留字符、映射

**文档完整性保护**

格式、公式、样式、结构

**脱敏文件输出 + 审计报告**

原文件不修改、结果可验证、全程本地运行

## 一、先明确脱敏规则

你提出的通配符替代方式比较有特点：不是完全隐藏，而是保留部分字符，让文档仍然具有一定可读性。

例如：

| 原始内容 | 脱敏结果 |
|--------|--------|
| 中国人民银行 | Z\*银行 |
| 张三 | Z\* |
| 李四 | L\* |
| 13812345678 | 138\*\*\*\*5678 |
| 510101199001011234 | 510\*\*\*\*\*\*\*\*\*\*\*1234 |
| 成都某某科技有限公司 | C\*\*\*\*\*\*有限公司 |
| 四川省成都市武侯区某某街道 | 四川省成都市\*\*\*\* |

这里需要区分两种脱敏机制：

1. **字符掩码**：按字符位置和保留规则生成通配符。
2. **实体脱敏**：先识别人名、公司名、机构名、地址等实体，再根据实体类别应用相应规则。

我建议将这两者分离，避免将识别逻辑和替换逻辑耦合在一起。

## 二、OfficeCLI 在整个系统中的定位

我看过了 [github.com](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com) 和它的命令参考。

它非常适合做这个项目的 Office 文档底层，但我不建议把整个产品建立在 OfficeCLI 的字符串替换功能上。

它有几个值得利用的能力：

| OfficeCLI 能力 | 在脱敏软件中的用途 |
|--------|--------|
| `view ... text` | 提取文档可读文本 |
| `view ... annotated` | 获取带结构信息的内容 |
| `get` / `query` | 定位段落、表格、单元格、幻灯片形状 |
| `set` | 修改指定内容 |
| `batch` | 批量提交文档修改 |
| `raw` / `raw-set` | 处理高级 OOXML 内容 |
| `validate` | 检查文档结构 |
| `dump` | 结构化导出和重放 |

OfficeCLI 采用单文件跨平台部署方式，支持 Windows、macOS、Linux，并且不要求安装 Microsoft Office。当前主要支持 `.docx`、`.xlsx`、`.pptx`。\[[GitHub - iOfficeAI/OfficeCLI: OfficeCLI is the first and best Office suite purpose-built for AI agents to read, edit, and automate Word, Excel, and PowerPoint files. Free, open-source, single binary, no Office installation required.](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com); [Home · iOfficeAI/OfficeCLI Wiki](https://github.com/iOfficeAI/OfficeCli/wiki?utm_source=chatgpt.com); [command reference · iOfficeAI/OfficeCLI Wiki](https://github.com/iOfficeAI/OfficeCLI/wiki/command-reference?utm_source=chatgpt.com)\]

### 一个需要特别注意的问题

Office 文档中的文字不一定是一个完整字符串。

例如 Word 中的：

```text
中国人民银行
```

底层可能被拆成：

```text
Run 1: 中国
Run 2: 人民
Run 3: 银行
```

如果直接对每个 Run 执行替换，就可能识别失败。

Excel 也有类似问题，例如一个身份证号码可能分布在不同单元格，或者存在于批注、文本框、公式引用中。

因此建议：

**先提取文档中的逻辑文本，进行实体识别，然后将替换位置映射回原始文档节点。**

不要直接对每个节点独立运行 NER。

## 三、脱敏识别引擎

我建议采用三级识别架构，不依赖在线大模型，也不要求用户配置 API。

(第一层：确定性识别)

**正则表达式 + 校验算法 + 规则词典**

身份证、手机号、银行卡、统一社会信用代码、邮箱、电话号码等。

---

(第二层：中文实体识别)

**本地 NER 模型**

人名、地名、地址、企业名称、组织机构名称等。

---

(第三层：业务词典)

**自定义实体库 + 历史识别结果 + 上下文规则**

企业内部简称、项目名称、部门、客户、供应商和特殊机构名称。

---

**实体融合与置信度计算**

合并重叠识别结果，消除重复实体，确定最终脱敏范围。

### 1\. 第一层：规则识别

这一层应该完全确定性，不需要 AI。

| 类型 | 识别方式 |
|--------|--------|
| 身份证 | 18 位号码正则 + 校验位 |
| 手机号 | 中国手机号规则 |
| 银行卡 | 数字长度 + Luhn 校验（适用时） |
| 统一社会信用代码 | 18 位结构 + 校验规则 |
| 邮箱 | 邮箱正则 |
| 电话号码 | 国内及国际电话号码规则 |
| 日期 | 日期格式识别，可配置是否脱敏 |

注意，规则匹配不能只靠正则。例如 18 位数字不一定就是身份证，需要结合日期、行政区划代码、校验位判断。

### 2\. 第二层：中文 NER

这是整个软件最重要的 AI 部分。

我建议优先评估以下技术：

| 技术 | 用途 | 评价 |
|--------|--------|--------|
| HanLP | 中文分词、NER、地址识别 | 值得重点测试 |
| LTP | 中文命名实体识别 | 适合轻量本地部署 |
| Transformers + ONNX Runtime | 运行本地中文 NER 模型 | 适合产品化 |
| GLiNER | 灵活的开放类别实体识别 | 适合补充识别 |

我倾向于使用 **ONNX Runtime + 中文 NER 模型** 作为最终产品的推理方案。

原因：

- 可以在 Windows、macOS、Linux 本地运行。
- 不需要 Python 运行环境。
- 不需要 GPU，CPU 即可运行。
- 可以将模型作为软件的离线资源包。
- 方便未来替换和升级模型。

需要注意：NER 模型对中文公司名、机构名、长地址的识别能力需要专门评测，不能假定一个通用模型就能准确覆盖全部实体。

### 3\. 第三层：用户自定义词典

这一层对于真实企业文档非常重要。

例如：

```yaml
organizations:
  - 中国人民银行
  - 国家开发银行
  - 成都某某科技有限公司

persons:
  - 张三
  - 李四

projects:
  - 嘉兴绳技项目
  - 某某数据中心建设项目
```

建议支持：

- 手工维护。
- 从 Excel 导入。
- 从历史文档中提取候选实体。
- 用户确认后加入词典。
- 不同项目使用不同词典。
- 同一实体在不同文件中保持一致的脱敏结果。

词典应该比 NER 模型拥有更高优先级。

### 4\. 一个重要的模型授权问题

这里有一个容易忽视的商业化风险：**开源代码的许可证不代表预训练模型也允许商业使用。**

例如 HanLP 源代码采用 Apache 2.0，但其部分预训练模型采用 CC BY-NC-SA 4.0 或研究教学用途授权。不能直接把所有 HanLP 模型打包进商业发行版。\[[GitHub - hankcs/HanLP: 中文分词 词性标注 命名实体识别 依存句法分析 成分句法分析 语义依存分析 语义角色标注 指代消解 风格转换 语义相似度 新词发现 关键词短语提取 自动摘要 文本分类聚类 拼音简繁转换 自然语言处理](https://github.com/hankcs/HanLP?utm_source=chatgpt.com); [GitHub - hankcs/HanLP: 中文分词 词性标注 命名实体识别 依存句法分析 成分句法分析 语义依存分析 语义角色标注 指代消解 风格转换 语义相似度 新词发现 关键词短语提取 自动摘要 文本分类聚类 拼音简繁转换 自然语言处理](https://github.com/hankcs/hanlp?utm_source=chatgpt.com); [Tutorial](https://hanlp.hankcs.com/docs/tutorial.html?utm_source=chatgpt.com)\]

LTP 提供本地人名、地名、机构名识别能力，可以作为另一个评估对象。\[[语言技术平台（ Language Technology Plantform](https://ltp.ai/docs/?utm_source=chatgpt.com); [语言技术平台（ Language Technology Plantform](https://ltp.ai/docs/ltp3.x/theory.html?utm_source=chatgpt.com)\]

我建议模型选型采取以下原则：

- 源代码许可证单独审查。
- 每个模型的权重许可证单独审查。
- 训练数据的授权单独审查。
- 优先选择明确允许商业使用、离线分发的模型。
- 不允许产品运行时自动下载模型。

最终可以设计为可插拔 NER Provider，避免被某一个 NLP 框架绑定。

## 四、通配符脱敏算法设计

这是产品的核心竞争力。我建议不要只有一种掩码方式，而是做成可配置的脱敏策略。

### 1\. 内置脱敏策略

**策略 A：首尾保留**

适合人名、身份证、手机号等

| 原文 | 结果 |
|--------|--------|
| 张三 | Z\* |
| 张三丰 | Z\*丰 |
| 13812345678 | 138\*\*\*\*5678 |
| 510101199001011234 | 510\*\*\*\*\*\*\*\*\*\*\*1234 |

---

**策略 B：首字母 + 尾部保留**

适合公司、机构、地名

| 原文 | 结果 |
|--------|--------|
| 中国人民银行 | Z\*银行 |
| 成都天府软件园 | C\*\*\*\*\*园 |
| 国家开发银行 | G\*\*\*银行 |

---

**策略 C：完全通配符**

适合需要更强隐藏的字段

| 原文 | 结果 |
|--------|--------|
| 张三 | \*\* |
| 中国人民银行 | \*\*\*\*\*\* |

---

**策略 D：保留指定关键词**

适合企业名称、机构名称

| 原文 | 结果 |
|--------|--------|
| 成都某某科技有限公司 | C\*\*\*\*\*\*有限公司 |
| 中国建设银行股份有限公司 | Z\*\*\*\*\*\*银行股份有限公司 |

### 2\. 脱敏规则配置

建议规则采用 JSON 或 YAML 存储。

例如：

```yaml
version: 1

policies:
  person:
    enabled: true
    strategy: initials
    keep_prefix: 1
    keep_suffix: 0

  id_card:
    enabled: true
    strategy: preserve_ends
    keep_prefix: 3
    keep_suffix: 4

  phone:
    enabled: true
    strategy: preserve_ends
    keep_prefix: 3
    keep_suffix: 4

  organization:
    enabled: true
    strategy: initials_and_suffix
    keep_prefix: 1
    keep_suffix: 2

  address:
    enabled: true
    strategy: hierarchical
    preserve_province: true
    preserve_city: true
    mask_detail: true

  company:
    enabled: true
    strategy: initials_and_suffix
    keep_prefix: 1
    preserve_suffix:
      - 有限公司
      - 股份有限公司
      - 集团
```

这里有一个技术细节：你希望的 `Z*银行` 并不是简单的首尾保留，而是需要识别拼音首字母和语义后缀。

例如：

```text
中国人民银行
    ↓
Z + * + 银行
    ↓
Z*银行
```

因此建议实现一个专门的 `EntityMasker`：

```rust
pub trait MaskStrategy {
    fn mask(
        &self,
        original: &str,
        entity_type: EntityType,
        policy: &MaskPolicy,
    ) -> String;
}
```

内置策略：

```text
InitialsMasker
PreserveEndsMasker
WildcardMasker
SuffixPreservingMasker
HierarchicalAddressMasker
DictionaryMasker
```

注意：中文首字母转换应使用本地拼音库，不能简单地取字符串首字符。

### 3\. 同一实体必须保持一致

例如一个文件中出现：

```text
中国人民银行
中国人民银行
中国人民银行成都分行
```

建议得到：

```text
Z*银行
Z*银行
Z*银行成都分行
```

这需要一个实体规范化和映射系统。

内部可以维护：

```json
{
  "中国人民银行": {
    "type": "organization",
    "masked": "Z*银行"
  },
  "张三": {
    "type": "person",
    "masked": "Z*"
  }
}
```

映射数据默认仅保存在本地，不写入输出文档，不放入普通日志。

还应该支持两种模式：

- **独立文件模式**：每个文件单独建立映射。
- **批次一致模式**：整个批次共用映射，保证跨文件同一实体一致。

建议批次一致模式作为默认选项。

### 4\. 实体重叠处理

例如：

```text
中国人民银行成都分行
```

可能同时识别出：

- 中国人民银行
- 成都
- 中国人民银行成都分行

不能简单地依次替换，否则会破坏结果。

建议采用：

1. 完整实体优先。
2. 更长实体优先。
3. 用户词典优先于普通 NER。
4. 根据实体嵌套关系决定是否允许子实体单独脱敏。
5. 对重叠冲突生成待确认项目。

---

## 五、文档处理技术架构

我推荐使用 Rust 作为产品主语言。

考虑到这个软件既有 GUI 又有 CLI，而且希望完全离线、跨平台，Rust 很合适。GUI 可以采用 egui，和你之前考虑的 Rust 桌面开发方向一致。

## 推荐技术栈

| 核心语言 | Rust |
|--------|--------|
| GUI | egui + eframe |
| CLI | clap |
| 异步任务 | Tokio |
| 并发 | Rayon / Tokio |
| 文档处理 | OfficeCLI |
| NER 推理 | ONNX Runtime（候选） |
| 正则识别 | regex + 自定义校验器 |
| 拼音处理 | 本地拼音库 |
| 配置 | Serde + YAML / JSON |
| 数据库 | SQLite（可选） |
| 安装打包 | 原生二进制 + 平台安装包 |

### 1\. 核心模块划分

建议整个工程采用 Workspace：

```text
offline-redactor/
│
├── Cargo.toml
│
├── crates/
│   ├── redactor-core/
│   │   ├── entity.rs
│   │   ├── detection.rs
│   │   ├── masking.rs
│   │   ├── policy.rs
│   │   └── mapping.rs
│   │
│   ├── redactor-ner/
│   │   ├── provider.rs
│   │   ├── onnx.rs
│   │   └── dictionary.rs
│   │
│   ├── redactor-office/
│   │   ├── officecli.rs
│   │   ├── docx.rs
│   │   ├── xlsx.rs
│   │   └── pptx.rs
│   │
│   ├── redactor-pipeline/
│   │   ├── scanner.rs
│   │   ├── processor.rs
│   │   ├── batch.rs
│   │   ├── validator.rs
│   │   └── report.rs
│   │
│   ├── redactor-cli/
│   │   └── main.rs
│   │
│   └── redactor-gui/
│       ├── app.rs
│       ├── pages/
│       └── components/
│
├── models/
├── policies/
├── dictionaries/
├── tests/
└── packaging/
```

核心原则是：GUI 和 CLI 共用完全相同的 `redactor-core` 和 `redactor-pipeline`。

不要分别开发两套处理逻辑。

### 2\. 文档处理流程

```mermaid

flowchart TD
    A["扫描输入文件"] --> B["识别文件格式"]
    B --> C["OfficeCLI 结构化提取"]
    C --> D["建立文本与原始节点映射"]
    D --> E["规则引擎识别"]
    D --> F["本地 NER 识别"]
    D --> G["自定义词典识别"]
    E --> H["实体合并与冲突处理"]
    F --> H
    G --> H
    H --> I["生成脱敏计划"]
    I --> J["预览 / 用户确认"]
    J --> K["执行节点替换"]
    K --> L["写入新文档"]
    L --> M["结构验证与二次扫描"]
    M --> N["输出文档和审计报告"]
```

其中最重要的是 `脱敏计划`。

建议在修改原始文档之前，先生成一份独立的修改清单：

```json
{
  "file": "合同.docx",
  "entities": [
    {
      "text": "中国人民银行",
      "type": "organization",
      "mask": "Z*银行",
      "confidence": 0.99,
      "approved": true
    },
    {
      "text": "张三",
      "type": "person",
      "mask": "Z*",
      "confidence": 0.96,
      "approved": true
    }
  ]
}
```

实际实现时，敏感原文清单应只存在于受控的内存或加密临时数据中，不能默认作为普通 JSON 报告落盘。

### 3\. OfficeCLI 的具体调用策略

我建议通过 Rust 的 `std::process::Command` 调用 OfficeCLI。

例如：

```bash
officecli view contract.docx annotated --json
```

提取 Excel：

```bash
officecli view finance.xlsx text --json
```

批量修改：

```bash
officecli batch contract.docx \
  --input updates.json \
  --json
```

修改之后：

```bash
officecli validate contract.docx --json
```

具体参数应在实现时根据锁定版本的 CLI Help 和 JSON Schema 验证，尤其要测试 `view` 输出中的原始节点路径与可修改属性之间的对应关系。

**不要把 OfficeCLI 的 `--replace` 当作完整脱敏引擎。** 它可以是简单替换的优化路径，但复杂实体识别、跨 Run 替换和批量实体映射仍然由我们的核心引擎负责。

## 六、Office 文档的特殊处理

这是实际开发中最容易产生质量问题的地方。

我建议按文件类型分别制定处理方案。

| 文件类型 | 重点处理范围 | 难度 |
|--------|--------|--------|
| DOCX | 段落、表格、页眉页脚、文本框、批注、脚注 | 中 |
| XLSX | 单元格、批注、文本框、隐藏 Sheet、超链接 | 中高 |
| PPTX | 文本框、形状、表格、备注、母版、幻灯片 | 中高 |

### Word

需要覆盖：

- 正文段落
- 表格中的文字
- 页眉和页脚
- 文本框
- 脚注和尾注
- 批注
- 超链接显示文字
- 文档属性中的作者、最后修改者
- 修订记录中的历史文本

尤其要注意修订记录。即使正文已经脱敏，原始内容仍可能存在于修订历史中。

### Excel

需要覆盖：

- 所有 Sheet，包括隐藏 Sheet
- 单元格文本
- 批注及备注
- 文本框和形状
- 图表标题及数据标签
- 超链接
- 定义名称
- 文档属性

还要考虑公式：

```excel
="张三"
```

或者：

```excel
=CONCAT(A1,B1)
```

如果公式中含有敏感字符串，应该识别；如果公式引用的单元格已经脱敏，则还要检查公式结果是否仍泄漏信息。

**特别建议：默认不修改公式结构，只处理确认属于敏感信息的文本常量，并对可能受影响的公式进行警告。**

### PowerPoint

除了幻灯片正文，还应处理：

- 演讲者备注
- 母版
- 布局
- 图表
- 形状
- 嵌入对象中的文字

### 一个必须提前设计的功能：文档元数据脱敏

很多人只关注正文，忘记了 Office 文件还可能保留：

- 作者姓名
- 公司名称
- 最后修改者
- 文档标题
- 自定义属性
- 批注作者
- 隐藏内容
- 修订历史

建议设置独立的「文档隐私清理」开关。

这和正文脱敏应该是两个独立功能。

---

## 七、GUI 设计

我建议不要设计成传统的文件转换器，而是设计成一个小型的专业文档隐私处理工作台。

### 主界面

**离线文档脱敏**

(本地模式)

---

## 批量处理

**拖入文件或文件夹**

DOCX · XLSX · PPTX

支持多文件及目录递归扫描

**脱敏类型**

人名

身份证件

手机号码

公司名称

机构名称

地址

---

**脱敏策略**

当前策略 (首尾保留 / 智能后缀)

**输出目录**

\./output/脱敏结果

[开始批量脱敏（界面示意）]

原文件只读 · 不联网 · 处理记录本地保存

### 第二个界面：识别结果审核

这个界面非常重要。

**识别结果预览** (待确认 2 项)

| 原始内容 | 类型 | 脱敏结果 |
|--------|--------|--------|
| 中国人民银行 | 机构 | Z\*银行 |
| 张三 | 人名 | Z\* |
| 13812345678 | 手机 | 138\*\*\*\*5678 |
| 成都高新区 | 地址 | 成都\*\*\*\* |
| 成都某某科技有限公司 | 公司 | C\*\*\*\*\*\*有限公司 |

---

已识别 128 项 待审核 2 项

示意界面：用户可以修改脱敏结果、忽略实体、批量接受同类识别结果。

建议审核支持：

- 按实体类别过滤。
- 修改单个实体的脱敏结果。
- 一键接受同一实体的所有出现位置。
- 排除误识别。
- 自定义实体类型。
- 查看原文上下文。
- 按文件查看识别结果。

审核结果应该作用于整个批次，而不仅仅是当前文件。

### 第三个界面：任务执行

显示：

- 当前处理文件。
- 已完成文件数。
- 当前识别实体数。
- 已脱敏实体数。
- 失败文件。
- 处理速度。
- 最终验证结果。

建议采用任务队列，允许暂停、取消、重试失败文件。

---

## 八、CLI 设计

GUI 和 CLI 必须调用同一套引擎。

我建议 CLI 命令尽量简单。

### 基本用法

```bash
# 单文件
redactor process contract.docx

# 批量文件
redactor process ./documents/

# 指定输出目录
redactor process ./documents/ \
  --output ./redacted/

# 递归处理
redactor process ./documents/ \
  --recursive

# 指定脱敏规则
redactor process ./documents/ \
  --policy ./policies/default.yaml

# 只扫描，不修改
redactor scan ./documents/

# 输出 JSON 报告
redactor scan ./documents/ \
  --format json \
  --report ./report.json

# 使用指定词典
redactor process ./documents/ \
  --dictionary ./dictionaries/company.yaml

# 只脱敏指定类别
redactor process ./documents/ \
  --types person,id_card,company

# 批次一致性
redactor process ./documents/ \
  --consistent-batch
```

### 建议的命令体系

| 命令 | 功能 |
|--------|--------|
| `scan` | 只识别，不修改 |
| `process` | 执行脱敏 |
| `preview` | 生成预览 |
| `validate` | 验证输出文件 |
| `dictionary` | 管理实体词典 |
| `policy` | 管理脱敏规则 |
| `models` | 查看本地模型 |
| `version` | 查看版本和组件信息 |

还应提供：

```bash
redactor --help
redactor --version
redactor config
redactor doctor
```

`doctor` 用来检查 OfficeCLI、模型文件、运行环境和目录权限。

---

## 九、完全离线与数据安全设计

我建议将离线作为产品架构的硬约束，而不是一个普通选项。

### 必须遵守的规则

1. 不调用任何在线 NLP API。
2. 不上传文档。
3. 不自动下载模型。
4. 不在日志中记录原始身份证、手机号和人名。
5. 不把实体映射表默认写入输出目录。
6. 原始文件不允许覆盖。
7. 临时文件使用独立工作目录。
8. 支持安全清理临时数据。

### 原始文件保护

采用：

```text
input/
  contract.docx

working/
  task-001/
    extracted/
    plan/
    temporary/

output/
  contract_redacted.docx

reports/
  task-001_report.json
```

原文件始终只读。

完成处理后：

- 检查输出是否存在。
- 检查输出能否正常打开。
- 检查文档结构。
- 对输出再次运行敏感信息扫描。
- 对残留敏感信息发出警告。

这里还有一个重要区别：

**实体脱敏不等于不可逆匿名化。**

例如 `张三 → Z*`，可能通过上下文重新识别身份；`中国人民银行 → Z*银行` 也可能直接暴露机构身份。因此产品应定位为可配置的隐私脱敏工具，而不是承诺达到不可重新识别的匿名化效果。

## 十、开发路线图

不建议一开始就做 PDF、OCR、图片、所有 Office 内部结构。应该先把 DOCX、XLSX、PPTX 的文本脱敏做扎实。

我建议分四个阶段。

1. **Phase 1：脱敏核心引擎**
   
   (最高优先级)
   
   - Rust Workspace。
   - CLI。
   - 正则识别。
   - 中文 NER Provider 接口。
   - 自定义词典。
   - 通配符算法。
   - JSON 脱敏报告。
   
   交付：能够对纯文本及 TXT 文件进行离线脱敏。
2. **Phase 2：Office 文档处理**
   
   - 集成 OfficeCLI。
   - DOCX、XLSX、PPTX。
   - 文本节点映射。
   - 跨 Run 实体替换。
   - 批量处理。
   - 输出验证。
   
   交付：真正可用的 Office 批量脱敏 CLI。
3. **Phase 3：桌面 GUI**
   
   - egui 界面。
   - 文件拖放。
   - 识别结果预览。
   - 人工审核。
   - 规则编辑。
   - 批次任务管理。
   
   交付：Windows、macOS、Linux 桌面软件。
4. **Phase 4：高级脱敏能力**
   
   - 文档元数据清理。
   - 实体跨文件一致性。
   - PDF 文本处理。
   - OCR 图片识别。
   - 嵌入对象检查。
   - 自定义业务实体模型。
   
   交付：完整的本地文档隐私处理平台。

## 十一、必须做的测试

建议准备一套专门的中文脱敏测试语料。

重点不是测试软件能否成功替换，而是测试它有没有漏掉敏感信息、有没有误伤正常内容。

| 测试维度 | 目标 |
|--------|--------|
| 人名识别 | 姓名、复姓、多人名单 |
| 公司识别 | 不同企业后缀、简称 |
| 机构识别 | 政府机关、银行、事业单位 |
| 地址识别 | 省市区街道、详细地址 |
| 证件识别 | 身份证、统一社会信用代码 |
| 结构识别 | 跨 Run、跨单元格 |
| 格式保持 | 字体、颜色、表格、图片 |
| 隐私清理 | 作者、批注、修订历史 |
| 批量处理 | 大量文件、损坏文件、重复文件 |
| 离线验证 | 断网运行、无外部请求 |

尤其建议设定几个验收指标：

- 规则类证件识别：有效测试样本 100% 覆盖。
- 词典命中：100% 正确执行。
- 人名、地址、机构识别：建立独立人工标注测试集，分别统计 Precision、Recall、F1。
- 文件结构：输出文件全部通过对应格式的打开和结构验证测试。
- 数据安全：扫描日志、临时目录、输出目录，确认没有未经授权的原文泄漏。

不要把 NER 的置信度直接当作脱敏正确率。实际文档中，漏识别通常比误识别更危险。

---

## 十二、我最终推荐的技术组合

## Offline Redactor

# Rust + egui + OfficeCLI + ONNX

建议作为项目初始技术基线

---

**核心架构**

- Rust：统一处理引擎
- egui：跨平台桌面 GUI
- clap：CLI
- OfficeCLI：Office 文档读写
- ONNX Runtime：离线中文 NER
- SQLite：可选的本地词典和任务数据库
  
  ---
  
  **首发支持**
  
  (DOCX) (XLSX) (PPTX) (TXT)
  
  **核心脱敏类别**
  
  **产品原则**
- 完全离线
- 原文件不覆盖
- 批量处理
- 实体一致性
- 规则可配置
- 人工审核
- CLI / GUI 共用引擎

## 十三、我认为还应该增加的两个功能

这两个功能会显著提高软件的实际价值。

**1\. 脱敏词典自动积累**

例如第一次处理一批合同：

```text
中国人民银行 → Z*银行
张三 → Z*
成都某某科技有限公司 → C******有限公司
```

用户审核后，可以把确认的实体加入本地词典。

下一批合同即使出现相同实体，也能准确识别，不再依赖 NER 模型。

**2\. 可控的实体一致性**

例如有 100 份合同：

- 同一个人，在所有文件中脱敏一致。
- 同一个公司，在所有文件中脱敏一致。
- 不同公司即使首字母相同，也不能错误合并。
- 不同批次可以独立处理。

这对于财务、合同、审计和企业档案非常有价值。

---

## 十四、正式开发前，我建议确定一个关键方向

有一个问题会直接影响软件的架构和开发工作量：

**你希望这个软件最终主要处理哪一类文件？**

**1\. 文件范围**

以 Word、Excel、PowerPoint 为主，先做好 Office

Office + PDF + TXT，最终支持各类文档

Office + PDF + 扫描件 + 图片，面向企业档案

---

**2\. 脱敏识别模式**

全自动识别和脱敏

先识别、预览，人工确认后脱敏

高置信度自动脱敏，低置信度人工审核

---

**3\. 隐私保护强度**

严格离线，任何情况下都不允许联网

默认离线，允许用户手动更新模型和词典

[确认开发方向]

确定之后，就可以进入下一步：制定一份能够直接交给 Codex / Claude Code 执行的工程实施方案，包括 Rust Workspace、OfficeCLI 适配接口、NER 模型选型、脱敏算法接口、测试样本和具体开发任务。

## Response:
12/15/2026, 10:15:06 AM · gpt-6

> **Designing technical specification**
>
> I’m outlining a cross-platform, offline-first document-redaction system. I’ll combine direct OOXML parsing for stable text spans with OfficeCLI for compatible operations and validation, while documenting formatting tradeoffs.
>
> **Designed technical specification**
>
> 
>
> **Searched 3 websites**
>
> 
>
> Worked for 45s

# Offline Redactor：正式工程实施方案

根据确定的规格，我建议将项目正式定义为：

**Offline Redactor - 完全离线的 Office 文档智能脱敏软件**

它不是 OfficeCLI 的简单 GUI 包装，而是一个以 Rust 为核心、OfficeCLI 为文档处理基础设施、内置本地中文实体识别模型的独立软件产品。

本次开发的目标是先交付一个真正可用的 Office 脱敏软件，而不是先搭建一个复杂的平台。

## 1\. 最终产品规格

# Offline Redactor

(开发规格已确定)

Local-first · Privacy-preserving · Cross-platform

**DOCX**

Word 文档

**XLSX**

Excel 工作簿

**PPTX**

PowerPoint 演示文稿

**CLI + GUI**

统一处理引擎

---

**核心识别类别**

人名、身份证件、手机号、地址、公司名称、机构名称。

**处理模式**

全自动识别、自动脱敏、自动验证，不需要逐条人工确认。

**隐私约束**

**任何情况下严格禁止联网**

不调用 API、不下载模型、不发送遥测、不进行联网检查。模型、规则、依赖全部随软件离线部署。

### 首版明确不做的事情

为了控制复杂度，建议 V1.0 暂不包含：

- PDF 和扫描件 OCR。
- 图片内容识别。
- 在线大模型接口。
- 云端任务管理。
- 多人协作和云端词典。
- 不可逆匿名化认证。
- 对任意嵌入式第三方文件的深度解包脱敏。

但是，Office 文件中可提取的正文、表格、备注、批注、元数据等应尽可能纳入处理范围；未支持的内容必须明确报告，不能默默跳过并宣称已经完全脱敏。

---

## 2\. 总体技术架构

我建议采用六层架构：

**Presentation Layer**

egui Desktop GUI / clap CLI

**Application Layer**

Task Manager / Batch Scheduler / Configuration

**Document Abstraction Layer**

DOCX / XLSX / PPTX Adapters / Text Mapping

**Recognition Engine**

Regex / NER / Dictionary

**Masking Engine**

Policies / Mapping / Wildcards

**Execution &amp; Validation Layer**

OOXML Modification / Integrity Check / Residual Scan

**Offline Runtime**

Bundled OfficeCLI / ONNX Models / Local Rules / SQLite

最重要的架构约束：

1. GUI 和 CLI 不允许有各自独立的脱敏实现。
2. 文档提取、实体识别、脱敏、修改、验证必须有统一接口。
3. OfficeCLI 只能通过适配器调用，不能让业务代码直接依赖其命令行输出。
4. NER 模型可替换，不能将某一个模型写死在业务逻辑里。
5. 所有任务必须能够在没有网络接口的环境中完成。

## 3\. OfficeCLI 集成方案：必须采用双通道适配

这里我想对之前的技术方案做一个重要的工程调整。

OfficeCLI 的能力比普通 Office CLI 更丰富。它有三层操作方式：

- L1：语义视图，`view`
- L2：DOM 结构操作，`get`、`query`、`set`
- L3：底层 OOXML，`raw`、`raw-set`

它支持 DOCX、XLSX、PPTX 的结构化操作，提供批处理、文档验证和单文件可执行程序。项目使用 Apache-2.0 许可证。\[[GitHub - iOfficeAI/OfficeCLI: OfficeCLI is the first and best Office suite purpose-built for AI agents to read, edit, and automate Word, Excel, and PowerPoint files. Free, open-source, single binary, no Office installation required.](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com); [OfficeCLI/README.md at main · iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI/blob/main/README.md?utm_source=chatgpt.com); [Home · iOfficeAI/OfficeCLI Wiki](https://github.com/iOfficeAI/OfficeCli/wiki?utm_source=chatgpt.com); [command reference · iOfficeAI/OfficeCLI Wiki](https://github.com/iOfficeAI/OfficeCLI/wiki/command-reference?utm_source=chatgpt.com)\]

但对于脱敏软件，不能只依靠 `view annotated` 的输出进行修改。

原因是我们需要精确知道每一个字符在原始 XML 中的位置。

### 3.1 推荐方案

## Office Adapter 双通道

**通道 A：OfficeCLI**

- 文档结构读取
- 语义内容查看
- DOM 操作
- 特定对象查询
- 修改后结构验证

**通道 B：原生 OOXML Adapter**

- ZIP 包解析
- XML 节点定位
- 文本 Run 映射
- 精确字符范围替换
- 保留原始格式与关系

**统一 Document Model**

两种通道最终输出统一文档结构和文本定位信息

我的建议是：

**OfficeCLI 负责 Office 结构理解和能力补充，原生 OOXML 负责精确文本定位和受控修改。**

这不是重复开发，而是为了保证脱敏结果可靠。

### 3.2 为什么需要原生 OOXML

假设 DOCX 内部 XML 是：

```xml
<w:p>
  <w:r>
    <w:t>中国人民</w:t>
  </w:r>
  <w:r>
    <w:t>银行</w:t>
  </w:r>
</w:p>
```

逻辑文本：

```text
中国人民银行
```

NER 识别：

```text
start = 0
end   = 6
entity = 中国人民银行
```

脱敏：

```text
Z*银行
```

修改时需要知道这段文本跨越了两个 XML Run。

建议采用以下修改策略：

1. 找到覆盖目标文本的全部 Run。
2. 保留第一个 Run 的格式。
3. 将脱敏结果写入第一个 Run。
4. 清空后续被覆盖的文字。
5. 不修改无关的 Run、样式、段落属性和 XML 关系。
6. 验证修改后的逻辑文本。

如果原文的首尾字符具有不同字体格式，默认采用首字符格式，并在审计信息中记录发生过格式合并。

Excel 单元格和 PowerPoint Shape 采用类似的定位方式，但各自有独立的 XML 结构适配器。

### 3.3 OfficeCLI 版本管理

我建议：

```text
vendor/
  officecli/
    windows-x64/
    macos-arm64/
    macos-x64/
    linux-x64/
```

不建议让用户安装软件后再下载 OfficeCLI。

OfficeCLI 官方支持这些平台的独立二进制，而且其安装流程存在自动更新机制。\[[GitHub - iOfficeAI/OfficeCLI: OfficeCLI is the first and best Office suite purpose-built for AI agents to read, edit, and automate Word, Excel, and PowerPoint files. Free, open-source, single binary, no Office installation required.](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com); [command reference · iOfficeAI/OfficeCLI Wiki](https://github.com/iOfficeAI/OfficeCLI/wiki/command-reference?utm_source=chatgpt.com)\]

因此必须做以下处理：

- 固定 OfficeCLI 版本。
- 随安装包一起发布。
- 不执行 `officecli install`。
- 不执行任何安装脚本。
- 不允许自动下载。
- 启动时设置 `OFFICECLI_SKIP_UPDATE=1`。
- 配置 `autoUpdate=false`。
- 禁止自动安装 MCP 和 Agent Skill。
- 所有 OfficeCLI 调用使用绝对路径。
- 版本不匹配时拒绝执行，而不是自动更新。

官方 README 提供了 `OFFICECLI_SKIP_UPDATE=1` 和 `autoUpdate false` 两种关闭自动更新的方式。\[[GitHub - iOfficeAI/OfficeCLI: OfficeCLI is the first and best Office suite purpose-built for AI agents to read, edit, and automate Word, Excel, and PowerPoint files. Free, open-source, single binary, no Office installation required.](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com); [command reference · iOfficeAI/OfficeCLI Wiki](https://github.com/iOfficeAI/OfficeCLI/wiki/command-reference?utm_source=chatgpt.com)\]

### 3.4 OfficeCLI Adapter 接口

```rust
#[async_trait::async_trait]
pub trait OfficeCliAdapter: Send + Sync {
    async fn version(&self) -> Result<String>;

    async fn inspect(
        &self,
        file: &std::path::Path,
    ) -> Result<OfficeDocumentInfo>;

    async fn validate(
        &self,
        file: &std::path::Path,
    ) -> Result<ValidationResult>;

    async fn view_text(
        &self,
        file: &std::path::Path,
    ) -> Result<String>;
}
```

这里不建议在第一版把 OfficeCLI 的每一个命令都封装进 Rust。

只封装项目实际使用的命令，避免形成庞大的无用接口。

另外，OfficeCLI 使用 Resident Mode 时，修改可能先存在于内存，必须执行 `save` 或 `close` 后才能让外部程序读取到最新文件。为了简化第一版的可靠性，我建议先使用直接模式：

```text
OFFICECLI_NO_AUTO_RESIDENT=1
```

后续确认批量操作性能不足，再引入 Resident Mode。\[[command reference · iOfficeAI/OfficeCLI Wiki](https://github.com/iOfficeAI/OfficeCLI/wiki/command-reference?utm_source=chatgpt.com)\]

---

## 4\. 仓库结构：直接采用 Rust Workspace

建议仓库名称：

`offline-redactor`

代码结构如下。这是我建议直接交给 Codex 创建的目录设计。

```text
offline-redactor/
│
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── .cargo/
│   └── config.toml
│
├── apps/
│   ├── redactor-cli/
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs
│   │       ├── commands/
│   │       └── output.rs
│   │
│   └── redactor-desktop/
│       ├── Cargo.toml
│       └── src/
│           ├── main.rs
│           ├── app.rs
│           ├── state.rs
│           ├── navigation.rs
│           ├── pages/
│           │   ├── home.rs
│           │   ├── tasks.rs
│           │   ├── rules.rs
│           │   ├── dictionary.rs
│           │   └── settings.rs
│           └── components/
│
├── crates/
│   ├── redactor-core/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── entity.rs
│   │       ├── span.rs
│   │       ├── policy.rs
│   │       ├── masking.rs
│   │       ├── mapping.rs
│   │       └── error.rs
│   │
│   ├── redactor-recognition/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── recognizer.rs
│   │       ├── regex/
│   │       ├── dictionary/
│   │       ├── ner/
│   │       ├── merger.rs
│   │       └── resolver.rs
│   │
│   ├── redactor-onnx/
│   │   └── src/
│   │       ├── runtime.rs
│   │       ├── tokenizer.rs
│   │       ├── inference.rs
│   │       ├── decoder.rs
│   │       └── model_manifest.rs
│   │
│   ├── redactor-office/
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── adapter.rs
│   │       ├── officecli/
│   │       ├── ooxml/
│   │       │   ├── package.rs
│   │       │   ├── xml.rs
│   │       │   └── relationships.rs
│   │       ├── docx/
│   │       │   ├── reader.rs
│   │       │   ├── mapper.rs
│   │       │   └── writer.rs
│   │       ├── xlsx/
│   │       │   ├── reader.rs
│   │       │   ├── mapper.rs
│   │       │   └── writer.rs
│   │       └── pptx/
│   │           ├── reader.rs
│   │           ├── mapper.rs
│   │           └── writer.rs
│   │
│   ├── redactor-pipeline/
│   │   └── src/
│   │       ├── scanner.rs
│   │       ├── planner.rs
│   │       ├── executor.rs
│   │       ├── batch.rs
│   │       ├── validator.rs
│   │       └── progress.rs
│   │
│   ├── redactor-security/
│   │   └── src/
│   │       ├── offline.rs
│   │       ├── temp.rs
│   │       ├── logging.rs
│   │       └── audit.rs
│   │
│   └── redactor-config/
│       └── src/
│           ├── settings.rs
│           ├── policies.rs
│           └── paths.rs
│
├── assets/
│   ├── models/
│   │   ├── manifest.json
│   │   ├── tokenizer/
│   │   └── ner/
│   ├── dictionaries/
│   ├── policies/
│   └── fonts/
│
├── vendor/
│   ├── officecli/
│   └── licenses/
│
├── configs/
│   ├── default.yaml
│   └── masking.yaml
│
├── tests/
│   ├── fixtures/
│   │   ├── docx/
│   │   ├── xlsx/
│   │   └── pptx/
│   ├── recognition/
│   ├── masking/
│   ├── integration/
│   └── offline/
│
├── scripts/
│   ├── verify_offline.sh
│   ├── package_models.py
│   └── build_release.sh
│
├── docs/
│   ├── ARCHITECTURE.md
│   ├── SECURITY.md
│   ├── OOXML_SUPPORT.md
│   ├── MODEL_LICENSES.md
│   └── DEVELOPMENT.md
│
└── packaging/
    ├── windows/
    ├── macos/
    └── linux/
```

### 模块职责

| Crate | 主要职责 |
|--------|--------|
| `redactor-core` | 实体、范围、策略、脱敏算法 |
| `redactor-recognition` | 规则、词典、NER 和实体融合 |
| `redactor-onnx` | 本地模型推理 |
| `redactor-office` | Office 文档读取和修改 |
| `redactor-pipeline` | 统一处理流程、批量任务 |
| `redactor-security` | 离线限制、临时文件、日志安全 |
| `redactor-config` | 配置管理 |
| `redactor-cli` | 命令行入口 |
| `redactor-desktop` | 桌面 GUI |

不要让 GUI 直接调用 OfficeCLI，也不要让 CLI 自己实现文件处理逻辑。

---

## 5\. Rust 依赖设计

以下是建议的依赖选型。正式开发时应锁定经过 CI 验证的版本，并把 `Cargo.lock` 纳入仓库。

### 5.1 基础依赖

| Crate | 用途 | 必要性 |
|--------|--------|--------|
| `serde` | 数据序列化 | 必须 |
| `serde_json` | JSON | 必须 |
| `serde_yaml` | YAML 配置 | 必须 |
| `thiserror` | 错误类型 | 必须 |
| `anyhow` | 应用层错误处理 | 推荐 |
| `tracing` | 结构化日志 | 必须 |
| `tracing-subscriber` | 日志输出 | 必须 |
| `clap` | CLI | 必须 |
| `tokio` | 异步任务 | 推荐 |
| `rayon` | CPU 并发 | 推荐 |
| `parking_lot` | 并发锁 | 可选 |
| `uuid` | 任务 ID | 推荐 |
| `chrono` | 时间处理 | 推荐 |

### 5.2 GUI

| Crate | 用途 |
|--------|--------|
| `eframe` | 桌面程序框架 |
| `egui` | UI |
| `rfd` | 文件选择 |
| `egui_extras` | 表格等扩展组件 |

建议继续使用 egui，不必再引入 Tauri、Electron 或 WebView。

egui 是 Rust 原生 GUI 方案，支持跨平台桌面开发。\[[egui](https://docs.rs/egui/latest/egui/?search=egui&utm_source=chatgpt.com); [egui](https://docs.rs/egui/latest/egui/?search=github_link_file&utm_source=chatgpt.com)\]

### 5.3 Office 文件

| Crate | 用途 |
|--------|--------|
| `zip` | OOXML ZIP 包 |
| `quick-xml` | XML 解析和写入 |
| `roxmltree` | XML 只读解析 |
| `tempfile` | 临时文件 |
| `sha2` | 文件指纹 |
| `walkdir` | 递归扫描目录 |
| `globset` | 文件过滤 |

其中：

- `zip` 负责 DOCX/XLSX/PPTX 容器。
- `quick-xml` 负责需要修改的 XML。
- `roxmltree` 负责只读分析。
- 不建议第一版自己重新序列化整个 OOXML 包。
- 对不需要修改的 XML 部件尽量保持原始字节不变。

### 5.4 NER 与 ONNX

建议：

- `ort`：ONNX Runtime Rust Binding。
- 本地 WordPiece 或 SentencePiece tokenizer。
- 自己实现 BIO/BIOES 标签解码器。
- 本地词典和拼音转换模块。

`ort` 提供 Rust 与 ONNX Runtime 的集成，并支持通过本地动态库加载运行时。\[[ort](https://docs.rs/ort/latest/ort/index.html?utm_source=chatgpt.com); [ort::environment](https://docs.rs/ort/latest/ort/environment/index.html?utm_source=chatgpt.com); [init\_from in ort::environment](https://docs.rs/ort/latest/ort/environment/fn.init_from.html?utm_source=chatgpt.com)\]

我的建议是第一版使用 CPU 推理，不启用 CUDA、CoreML 或其他执行提供程序。

理由：

1. 三个平台行为更容易保持一致。
2. 不需要用户安装显卡驱动。
3. 文档脱敏的计算量通常不需要 GPU。
4. 避免引入不同硬件上的模型精度和兼容性差异。

注意：ONNX Runtime 原生库不能依赖用户系统临时下载，必须作为经过测试的安装资源随软件一起分发。构建阶段也要关闭自动下载，采用离线预缓存和 `cargo vendor`。

---

## 6\. 核心数据结构与接口定义

这是 Codex/Claude Code 开发时最应该严格遵守的部分。

建议先定义稳定的数据协议，再让各个模块独立开发。

### 6.1 实体类型

文件：`crates/redactor-core/src/entity.rs`

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    Person,
    IdCard,
    Phone,
    BankCard,
    CreditCode,
    Address,
    Company,
    Organization,
    Email,
    Telephone,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: String,
    pub entity_type: EntityType,

    // 原始文本，仅用于内存处理
    #[serde(skip_serializing)]
    pub original: String,

    // UTF-8 字节偏移，左闭右开
    pub start: usize,
    pub end: usize,

    pub confidence: f32,

    pub source: RecognitionSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RecognitionSource {
    Regex,
    Dictionary,
    Ner,
    UserRule,
}
```

这里有一个重要约束：

`original` 不应该被默认序列化。

实体原文不应该进入普通日志、CLI 运行记录或审计报告。

### 6.2 文本定位接口

文件：`crates/redactor-office/src/adapter.rs`

```rust
#[derive(Debug, Clone)]
pub struct DocumentTextBlock {
    pub block_id: String,
    pub text: String,
    pub source: DocumentSource,
}

#[derive(Debug, Clone)]
pub enum DocumentSource {
    WordParagraph {
        part: String,
        paragraph_path: String,
    },

    ExcelCell {
        part: String,
        sheet: String,
        cell: String,
    },

    PowerPointShape {
        part: String,
        slide: usize,
        shape_id: String,
    },
}

#[derive(Debug, Clone)]
pub struct TextSegment {
    pub start: usize,
    pub end: usize,
    pub anchor: SourceAnchor,
}

#[derive(Debug, Clone)]
pub struct SourceAnchor {
    pub part_name: String,
    pub xml_path: String,
    pub node_kind: String,
    pub node_index: usize,
}
```

实际实现中，`DocumentTextBlock` 还应该有一个 `Vec<TextSegment>`。

例如：

```text
逻辑文本：中国人民银行

Segment 1:
  text = 中国人民
  start = 0
  end = 12

Segment 2:
  text = 银行
  start = 12
  end = 18
```

这里的 start/end 是 UTF-8 字节位置，不是中文字符数量。

这样可以避免中文字符串、emoji、混合语言文本造成偏移错误。

建议采用半开区间 `[start, end)`。

### 6.3 文档适配器接口

```rust
use std::path::Path;

#[async_trait::async_trait]
pub trait DocumentAdapter: Send + Sync {
    fn supports(&self, path: &Path) -> bool;

    async fn inspect(
        &self,
        path: &Path,
    ) -> Result<DocumentInfo>;

    async fn extract(
        &self,
        path: &Path,
    ) -> Result<Vec<DocumentTextBlock>>;

    async fn apply(
        &self,
        source: &Path,
        output: &Path,
        plan: &RedactionPlan,
    ) -> Result<ApplyResult>;

    async fn validate(
        &self,
        output: &Path,
    ) -> Result<DocumentValidation>;
}
```

三个文档格式分别实现：

```rust
DocxAdapter
XlsxAdapter
PptxAdapter
```

不要把三个格式的 XML 修改逻辑写进同一个巨大文件。

### 6.4 识别引擎接口

文件：`crates/redactor-recognition/src/recognizer.rs`

```rust
#[async_trait::async_trait]
pub trait EntityRecognizer: Send + Sync {
    fn name(&self) -> &'static str;

    async fn recognize(
        &self,
        text: &str,
    ) -> Result<Vec<Entity>>;
}
```

实现：

```rust
RegexRecognizer
DictionaryRecognizer
OnnxNerRecognizer
```

统一组合：

```rust
pub struct RecognitionEngine {
    recognizers: Vec<Box<dyn EntityRecognizer>>,
}

impl RecognitionEngine {
    pub async fn recognize(
        &self,
        text: &str,
    ) -> Result<Vec<Entity>> {
        // 1. 并行执行各识别器
        // 2. 合并结果
        // 3. 解决重叠
        // 4. 返回确定的实体集合
        todo!()
    }
}
```

识别器之间可以并行，但最终的实体冲突解决必须确定性执行。

### 6.5 脱敏规则接口

文件：`crates/redactor-core/src/policy.rs`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaskPolicy {
    pub entity_type: EntityType,
    pub enabled: bool,
    pub strategy: MaskStrategy,
    pub keep_prefix: usize,
    pub keep_suffix: usize,
    pub wildcard: String,
    pub preserve_suffix: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MaskStrategy {
    PreserveEnds,
    Initials,
    InitialsAndSuffix,
    Wildcard,
    HierarchicalAddress,
    DictionaryMapping,
}
```

核心算法：

```rust
pub trait Masker: Send + Sync {
    fn mask(
        &self,
        entity: &Entity,
        policy: &MaskPolicy,
    ) -> Result<String>;
}
```

建议首版提供以下实现：

```text
PersonMasker
IdCardMasker
PhoneMasker
CompanyMasker
OrganizationMasker
AddressMasker
GenericMasker
```

尤其注意地址脱敏不能简单按照字符串长度掩码。

建议分层识别：

```text
四川省
  成都市
    武侯区
      某某街道
        某某路
          88号
```

根据策略保留省、市、区等行政区划，详细门牌地址掩码。

### 6.6 脱敏计划接口

文件：`crates/redactor-pipeline/src/planner.rs`

```rust
#[derive(Debug, Clone)]
pub struct RedactionPlan {
    pub file_id: String,
    pub replacements: Vec<Replacement>,
}

#[derive(Debug, Clone)]
pub struct Replacement {
    pub block_id: String,
    pub start: usize,
    pub end: usize,

    pub masked_text: String,
    pub entity_type: EntityType,
    pub confidence: f32,
}
```

计划执行之前，必须执行：

- 边界检查。
- 字符范围检查。
- 重叠检查。
- 替换结果检查。
- 原文和脱敏结果相同的无效替换过滤。

所有替换位置基于原始文本，不允许在执行过程中使用前一个替换后的文本偏移。

执行替换时必须按从后往前的顺序处理同一文本块，避免位置漂移。

### 6.7 批量任务接口

```rust
#[derive(Debug, Clone)]
pub struct BatchTask {
    pub task_id: String,
    pub input_files: Vec<std::path::PathBuf>,
    pub output_dir: std::path::PathBuf,
    pub policy: MaskPolicySet,
    pub max_parallel: usize,
}

#[derive(Debug, Clone)]
pub struct TaskProgress {
    pub total_files: usize,
    pub completed_files: usize,
    pub failed_files: usize,
    pub detected_entities: usize,
    pub masked_entities: usize,
}

#[derive(Debug, Clone)]
pub enum TaskEvent {
    Started,
    FileStarted(String),
    FileCompleted(String),
    FileFailed(String),
    Progress(TaskProgress),
    Finished,
}
```

GUI 通过任务事件更新进度，CLI 通过同样的事件显示终端进度。

这样可以保证两种运行方式具有一致的行为。

---

## 7\. 本地中文 NER 模型方案

这是我建议单独安排一个技术验证阶段的模块，不要直接让 Codex 自己随便选择一个模型。

### 7.1 模型结构

建议采用：

## Chinese NER Inference

**原始中文文本**

**Tokenizer**

WordPiece / SentencePiece

**Chinese BERT / RoBERTa NER**

ONNX Runtime · CPU

**BIO 标签解码**

PER / LOC / ORG 等实体

**实体结果**

人名 / 地址 / 公司 / 机构

### 7.2 不建议首版使用通用大语言模型

原因：

- 运行成本和内存开销较高。
- 输出不够确定。
- 可能漏掉实体。
- JSON 输出需要额外约束。
- 不适合大量文档的稳定批处理。

BERT 系列 NER 模型更适合这个任务。

### 7.3 模型选型与测试

建议建立三种候选：

| 候选 | 识别方向 | 作用 |
|--------|--------|--------|
| Chinese BERT NER | 人名、地名、机构名 | 基线模型 |
| Chinese RoBERTa NER | 通用中文实体 | 对比模型 |
| 专门训练的企业实体 NER | 公司、机构、地址 | 最终增强模型 |

模型必须在自己的中文文档测试集上评测。

特别要测试：

```text
张三
欧阳修
中国人民银行
中国建设银行成都分行
成都高新区某某科技有限公司
四川省成都市武侯区某某街道88号
```

测试重点：

- 人名与普通词语的区分。
- 公司简称和完整名称。
- 公司名称中的行政区划。
- 机构与公司之间的边界。
- 地址的层级边界。
- 同一实体在不同上下文中的识别。

### 7.4 模型打包

建议：

```text
assets/models/ner/
  model.onnx
  tokenizer.json
  vocab.txt
  labels.json
  config.json
  model-manifest.json
```

`model-manifest.json`：

```json
{
  "name": "offline-chinese-ner",
  "version": "1.0.0",
  "format": "onnx",
  "runtime": "onnxruntime",
  "language": "zh",
  "max_sequence_length": 512,
  "labels": [
    "O",
    "B-PER",
    "I-PER",
    "B-LOC",
    "I-LOC",
    "B-ORG",
    "I-ORG"
  ],
  "license": "REQUIRES_VERIFICATION",
  "sha256": "REPLACE_WITH_ACTUAL_HASH"
}
```

这里的许可证占位符必须在正式打包前替换成真实授权信息。

**模型选择的验收门槛：**

- 允许商业使用。
- 允许离线部署。
- 允许模型权重随软件分发。
- Tokenizer 和训练权重均有明确授权。
- 可以在 CPU 上运行。
- 可以通过 ONNX Runtime 本地加载。
- 不存在运行时联网依赖。

我建议将 NER 模型选型作为独立任务，先用测试集决定模型，而不是为了赶进度随便集成一个 Hugging Face 模型。

---

## 8\. 通配符算法详细规格

这一部分需要明确，否则不同开发者会实现出不同结果。

### 8.1 中文首字母策略

你希望的：

```text
中国人民银行 → Z*银行
```

应当采用：

1. 找到可保留的业务后缀。
2. 对前面的主体部分计算拼音首字母。
3. 默认保留主体的第一个拼音首字母。
4. 其余字符替换为 `*`。
5. 将保留后缀拼接回来。

例如：

```text
中国人民银行
主体：中国人民
后缀：银行

结果：Z*银行
```

英文名称则保留首字母：

```text
Apple Inc. → A* Inc.
```

数字和特殊符号是否保留，必须通过规则配置。

### 8.2 公司后缀处理

需要建立一份后缀词典：

```yaml
company_suffixes:
  - 有限责任公司
  - 股份有限公司
  - 有限公司
  - 集团有限公司
  - 集团
  - 合伙企业
  - 分公司
  - 子公司

organization_suffixes:
  - 银行
  - 医院
  - 大学
  - 学院
  - 研究院
  - 管理局
  - 委员会
  - 办公室
```

后缀应采用最长匹配。

但是不能只依据后缀判断实体类型。比如「成都大学」是机构，而「成都大学科技有限公司」可能是企业。

### 8.3 证件号码掩码

建议：

```text
身份证：
510101199001011234
→ 510***********1234

手机号：
13812345678
→ 138****5678

银行卡：
6222021234567890123
→ 6222***********0123

统一社会信用代码：
91510100XXXXXXXXXX
→ 915*************XXX
```

所有字符数量应按实际字符位置计算。

不要通过固定字符串替换实现。

### 8.4 一致性映射

我建议将实体映射分为三个作用域：

| 范围 | 用途 |
|--------|--------|
| 单文件 | 单文件内部保持一致 |
| 单批次 | 多文件共享脱敏结果 |
| 用户词典 | 后续批次继续使用 |

实体的身份匹配不能仅使用脱敏结果。

例如：

```text
中国银行
成都银行
```

它们可能都得到类似的首字母掩码，但绝对不能因此被视为同一个实体。

内部使用：

```rust
pub struct EntityKey {
    pub entity_type: EntityType,
    pub normalized_hash: String,
}
```

其中 `normalized_hash` 使用本地带密钥的 HMAC-SHA256，而不是普通 SHA256，减少从映射文件反推常见人名、公司名的风险。

默认映射表只保存在内存中；用户显式启用跨批次一致性时，才使用加密的本地映射库。

---

## 9\. OOXML 文件处理的详细规格

这是整个软件最需要大量测试的地方。

### 9.1 DOCX 处理范围

首版需要建立如下部件清单：

| OOXML 部件 | 处理内容 |
|--------|--------|
| `word/document.xml` | 正文 |
| `word/header*.xml` | 页眉 |
| `word/footer*.xml` | 页脚 |
| `word/footnotes.xml` | 脚注 |
| `word/endnotes.xml` | 尾注 |
| `word/comments.xml` | 批注 |
| `word/numbering.xml` | 编号文字 |
| `word/settings.xml` | 修订相关设置 |
| `word/commentsExtended.xml` 等 | 扩展批注信息，按版本支持 |

还要检查：

- 文本框。
- 超链接显示文字。
- 内容控件。
- 域代码。
- 修订记录。
- 作者和文档属性。

修订记录需要特别处理：不能只改当前正文，还必须检查 `w:ins`、`w:del` 中保存的历史文本。

如果发现不能安全处理的修订结构，应该将文件标记为验证不通过。

### 9.2 XLSX 处理范围

```text
xl/workbook.xml
xl/worksheets/*.xml
xl/sharedStrings.xml
xl/comments*.xml
xl/drawings/*.xml
xl/charts/*.xml
xl/tables/*.xml
xl/externalLinks/*.xml
docProps/*.xml
```

重点：

- 遍历所有 Sheet，包括隐藏 Sheet。
- 处理 Shared Strings。
- 处理 Inline Strings。
- 处理批注。
- 处理 Drawing 中的文本框。
- 处理图表标题和数据标签。
- 检查定义名称。
- 检查超链接。
- 识别公式中的文本常量。

**公式策略：**

第一版默认不修改公式的计算逻辑。

但是如果公式包含敏感字面量，或者引用了已经脱敏的单元格，则需要检查公式和显示结果之间是否存在泄漏。无法保证一致性时，标记为未完全验证。

### 9.3 PPTX 处理范围

```text
ppt/slides/slide*.xml
ppt/notesSlides/notesSlide*.xml
ppt/slideMasters/slideMaster*.xml
ppt/slideLayouts/slideLayout*.xml
ppt/comments/*.xml
ppt/charts/*.xml
```

需要注意：

- 幻灯片正文。
- Shape 和 TextBox。
- 表格。
- 演讲者备注。
- 母版。
- 布局。
- 图表。
- SmartArt。
- 嵌入对象。

首版可以优先处理 XML 中直接存在的文字。

嵌入式 Excel、OLE 对象、SmartArt 等复杂内容，必须进行发现和覆盖范围报告，不能把未处理内容当成已经脱敏。

### 9.4 XML 修改原则

这是必须写入开发规范的内容：

1. 不允许将整个 XML 转换成纯文本后做字符串替换。
2. 不允许丢弃未知 XML 节点。
3. 不允许破坏命名空间。
4. 不允许删除无关 Relationship。
5. 不允许修改不相关的样式定义。
6. 不允许改变图片和附件二进制内容。
7. 不允许覆盖源文件。
8. 输出必须能被 ZIP 和 XML 解析器重新打开。

建议对原始 ZIP 包做增量修改，只替换确实需要变化的 XML 部件。

---

## 10\. 全自动处理 Pipeline

整个 Pipeline 应当是固定的、可测试的状态机。

```mermaid

flowchart TD
    A["输入文件扫描"] --> B["文件类型检查"]
    B --> C["ZIP / OOXML 完整性检查"]
    C --> D["文档结构提取"]
    D --> E["构建逻辑文本与节点映射"]
    E --> F["规则识别"]
    E --> G["本地 NER"]
    E --> H["词典匹配"]
    F --> I["实体融合"]
    G --> I
    H --> I
    I --> J["冲突消解"]
    J --> K["脱敏计划生成"]
    K --> L["一致性映射"]
    L --> M["创建临时输出"]
    M --> N["执行 OOXML 修改"]
    N --> O["OfficeCLI 验证"]
    O --> P["二次敏感信息扫描"]
    P --> Q{"验证通过？"}
    Q -->|是| R["原子提交输出"]
    Q -->|否| S["标记失败并清理临时文件"]
```

### 10.1 失败处理

必须遵守：

- 原始文件不修改。
- 单文件失败不影响其他文件。
- 单文件输出采用临时文件 + 原子重命名。
- 不允许输出半成品。
- 失败原因写入报告。
- 不在错误信息中包含敏感原文。
- 支持重新处理失败文件。

### 10.2 二次扫描

这是全自动模式的安全核心。

例如：

```text
原始文件：
中国人民银行与张三签订合同。

第一次脱敏：
Z*银行与Z*签订合同。

第二次扫描：
检查是否仍存在中国人民银行、张三等原始实体。
```

还需要注意，扫描时不能将 `Z*银行` 再次识别为敏感公司名，否则会出现重复掩码。

因此，二次扫描必须结合：

- 脱敏映射表。
- 已处理实体记录。
- 规则识别。
- 文档结构检查。

对于无法检查的内容，应返回 `INCOMPLETE`，而不是 `PASS`。

---

## 11\. 严格离线安全设计

这是本项目区别于普通文档处理工具的关键要求。

我建议建立独立的 `redactor-security` 模块，所有程序入口启动时必须首先经过安全初始化。

### 11.1 禁止联网的实现要求

不能只在 README 中写一句“不联网”。

需要在代码和发行流程中落实。

| 项目 | 实施方式 |
|--------|--------|
| OfficeCLI 自动更新 | 禁用 |
| 模型下载 | 禁止 |
| HTTP 客户端 | 核心依赖禁止 |
| 遥测 | 禁止 |
| 崩溃上传 | 禁止 |
| 在线许可证验证 | 禁止 |
| 自动更新检查 | 禁止 |
| MCP 服务 | 不启用 |
| 云端 AI | 不提供接口 |
| 远程日志 | 不存在 |

建议在安全模块中加入：

```rust
pub struct OfflineRuntime {
    pub allow_network: bool,
    pub allow_auto_update: bool,
    pub allow_remote_models: bool,
    pub allow_telemetry: bool,
}

impl OfflineRuntime {
    pub fn strict() -> Self {
        Self {
            allow_network: false,
            allow_auto_update: false,
            allow_remote_models: false,
            allow_telemetry: false,
        }
    }
}
```

但是要明确：这个结构体本身不是操作系统级网络隔离。

### 11.2 更严格的隔离

建议增加三层防护：

**第一层：依赖控制**

- 不引入 HTTP Client。
- 不引入 WebSocket Client。
- 不引入自动更新 SDK。
- 禁止模型加载 URL。
- 使用本地文件路径加载所有资源。

**第二层：运行控制**

- 禁止 OfficeCLI 自动更新。
- 不启动本地 HTTP 服务。
- 不启动 MCP 服务。
- 不允许外部插件。
- 不执行用户配置的远程命令。

**第三层：发行验证**

在 CI 中进行网络监控测试：

```text
启动 GUI
启动 CLI
扫描文档
执行脱敏
批量处理
执行 OfficeCLI
加载 NER 模型
生成报告
```

测试期间监控进程树及子进程的网络连接。

在 Linux 测试环境使用网络命名空间或防火墙阻断外网；macOS 和 Windows 通过系统防火墙进行等效验证。

严格要求：所有功能在没有网络的环境中正常工作。

### 11.3 构建时离线

建议建立离线构建流程：

```bash
# 开发机准备依赖
cargo vendor vendor/cargo

# 禁止联网构建
cargo build --offline --locked --release

# 测试
cargo test --offline --locked

# 检查格式
cargo fmt --check

# 静态检查
cargo clippy --offline --locked --all-targets
```

正式发行时，必须预先准备好：

- Rust 工具链。
- Cargo 依赖。
- OfficeCLI 二进制。
- ONNX Runtime 动态库。
- NER 模型。
- Tokenizer。
- 规则词典。
- 字体。

不要让安装程序在第一次运行时下载任何资源。

---

## 12\. CLI 产品规格

建议最终二进制名称为：

```text
redactor
```

### 12.1 命令设计

```bash
# 查看版本
redactor version

# 查看本地运行环境
redactor doctor

# 查看模型状态
redactor models list

# 单文件脱敏
redactor process ./合同.docx

# 批量处理
redactor process ./documents/ \
  --recursive \
  --output ./output/

# 指定规则
redactor process ./documents/ \
  --policy ./policies/default.yaml

# 只处理指定类别
redactor process ./documents/ \
  --types person,id_card,phone

# 生成脱敏报告
redactor process ./documents/ \
  --report ./reports/result.json

# 只识别，不修改
redactor scan ./documents/

# 验证脱敏文件
redactor validate ./output/

# 查看脱敏规则
redactor policy show default
```

### 12.2 默认配置

`configs/default.yaml`

```yaml
application:
  name: Offline Redactor
  language: zh-CN

security:
  offline: true
  auto_update: false
  telemetry: false
  remote_models: false
  external_api: false

processing:
  recursive: true
  overwrite: false
  preserve_structure: true
  max_parallel_files: 2
  continue_on_error: true

recognition:
  regex: true
  dictionary: true
  ner: true

masking:
  wildcard: "*"
  consistent_batch: true
  preserve_format: true

validation:
  enabled: true
  second_scan: true
  reject_incomplete: true

logging:
  level: info
  include_original_text: false
```

这里 `max_parallel_files: 2` 是一个保守默认值，后续根据测试调整。

### 12.3 CLI 退出码

| 退出码 | 意义 |
|--------|--------|
| 0 | 全部处理成功 |
| 1 | 参数或配置错误 |
| 2 | 部分文件处理失败 |
| 3 | 全部文件处理失败 |
| 4 | 验证失败 |
| 5 | 离线环境或安全检查失败 |
| 6 | 模型或运行时错误 |

CLI 必须支持 JSON 输出，方便其他自动化程序调用。

---

## 13\. GUI 实施规格

GUI 不需要做得复杂，先实现四个主页面。

**Offline Redactor**

(本地运行)

---

**工作台**

**拖入 Word / Excel / PowerPoint**

支持文件和文件夹

# 128

待处理文件

# 0

失败文件

---

**自动脱敏类别**

人名

身份证件

手机号

地址

公司名

机构名

---

**处理模式** (全自动)

**输出目录** \./output/

[开始脱敏（界面规格示意）]

非实际运行界面

### GUI 页面规划

| 页面 | 功能 |
|--------|--------|
| 工作台 | 添加文件、设置输出目录、开始处理 |
| 任务中心 | 进度、错误、任务记录 |
| 脱敏规则 | 类别、掩码策略、后缀词典 |
| 系统设置 | 模型状态、OfficeCLI 版本、离线状态 |

全自动模式下不需要审核步骤，但建议提供一个可选的结果预览功能。

### GUI 的技术约束

GUI 只负责：

- 展示配置。
- 提交任务。
- 接收任务事件。
- 展示处理结果。
- 修改本地规则。

所有文档处理必须由 `redactor-pipeline` 执行。

任务运行过程中不能阻塞 GUI 主线程。

---

## 14\. 分阶段开发任务：直接交给 Codex / Claude Code

建议分为六个 Milestone。

不要一次性让 Agent 生成所有代码，否则 Office XML 处理、NER 和 GUI 很容易混在一起，后期难以维护。

## 开发里程碑

1. **M0 - 项目初始化与技术验证**
   
   (必须先完成)
   
   - 创建 Workspace。
   - 固定 Rust 工具链。
   - 确定 OfficeCLI 版本。
   - 完成三种 Office 文档的读取实验。
   - 验证跨 Run 文本映射。
   - 完成 ONNX CPU 推理实验。
   - 验证无网络启动。
   
   交付：技术验证报告和最小可运行程序。
2. **M1 - 核心脱敏引擎**
   
   - 实体类型定义。
   - UTF-8 字节偏移。
   - 正则识别。
   - 自定义词典。
   - 掩码算法。
   - 实体映射。
   - 冲突消解。
   - 单元测试。
   
   交付：TXT 脱敏 CLI。
3. **M2 - NER 本地模型**
   
   - 候选模型评测。
   - 授权检查。
   - ONNX 导出。
   - Tokenizer 集成。
   - BIO 解码。
   - 实体融合。
   - CPU 性能测试。
   
   交付：完全离线中文实体识别。
4. **M3 - Office 文档引擎**
   
   - DOCX Adapter。
   - XLSX Adapter。
   - PPTX Adapter。
   - OOXML 修改。
   - 批量处理。
   - 元数据清理。
   - 二次扫描。
   - 文件完整性验证。
   
   交付：Office 批量脱敏 CLI。
5. **M4 - GUI**
   
   - egui 主窗口。
   - 文件拖放。
   - 规则管理。
   - 任务队列。
   - 处理进度。
   - 结果统计。
   - 错误报告。
   
   交付：跨平台桌面版。
6. **M5 - 安全与发行**
   
   - 网络隔离测试。
   - 依赖离线打包。
   - 三平台构建。
   - 模型授权清单。
   - 安装包。
   - 完整回归测试。
   
   交付：V1.0 正式发行版。

### 建议的开发顺序

M0 → M1 → M2 → M3 → M4 → M5。

特别注意：M0 的 OfficeCLI 实验不能省略。我们必须先证明能够准确获取原文的字符范围并定位回 XML，再开始编写正式的 Office Writer。

### 14.1 每个阶段的验收标准

| 阶段 | 必须通过的验收 |
|--------|--------|
| M0 | 三种文件读取实验成功；跨 Run 定位可行；断网可运行 |
| M1 | 所有掩码算法测试通过；相同输入产生相同结果 |
| M2 | NER CPU 推理正常；模型无下载；测试集指标达到约定门槛 |
| M3 | Office 文档结构保持；无关内容不丢失；二次扫描正常 |
| M4 | GUI 不阻塞；批量任务可以取消、重试 |
| M5 | 三个平台安装包可用；断网全流程测试通过 |

建议 M3 另外建立一个 100 份左右的测试文档集合，包含正常合同、复杂 Excel、包含文本框的 PPT、含有修订记录的 Word 等。

---

# 15\. 给 Codex / Claude Code 的执行指令

下面这份内容可以直接保存为仓库根目录的 `IMPLEMENTATION_SPEC.md`，作为开发 Agent 的主规格文件。

我建议采用分阶段执行，而不是一次性要求 Agent 开发整个产品。

**document: **

# Offline Redactor - Implementation Specification

## 1. Project Goal

Build a fully offline, cross-platform Office document desensitization application.

Product name: Offline Redactor

Primary language: Rust.

Supported platforms:
- Windows x64
- macOS Apple Silicon
- macOS Intel
- Linux x64

Supported formats:
- DOCX
- XLSX
- PPTX

Interfaces:
- Native desktop GUI using egui/eframe.
- CLI using clap.

Recognition mode:
- Fully automatic detection and masking.
- No mandatory manual review.

Privacy requirement:
- Absolutely no network access at runtime.
- No HTTP API.
- No cloud AI.
- No telemetry.
- No automatic model downloads.
- No automatic updates.
- No remote license checks.

## 2. Architecture

Use Rust Workspace.

Core crates:
- redactor-core
- redactor-recognition
- redactor-onnx
- redactor-office
- redactor-pipeline
- redactor-security
- redactor-config

Applications:
- redactor-cli
- redactor-desktop

All business logic must be shared between CLI and GUI.

## 3. OfficeCLI Integration

Use the official iOfficeAI/OfficeCLI project.

Repository:
https://github.com/iOfficeAI/OfficeCLI

Vendor the official platform-specific binary.

Do not run installation scripts or download binaries at runtime.

Disable automatic updates:
- OFFICECLI_SKIP_UPDATE=1
- autoUpdate=false

Do not start MCP or any local HTTP service.

Use OfficeCLI for document inspection, structural queries and validation.

Implement native OOXML adapters for precise text extraction, source mapping and controlled modifications.

Do not use plain string replacement as the primary document modification mechanism.

## 4. Document Processing

Implement independent adapters:
- DocxAdapter
- XlsxAdapter
- PptxAdapter

Preserve:
- Original files.
- XML relationships.
- Formatting.
- Styles.
- Images.
- Embedded resources.
- Unmodified XML parts.

Support logical text spanning multiple OOXML runs.

Use UTF-8 byte offsets with half-open ranges [start, end).

Use temporary output files and atomic commit.

Never overwrite source documents.

## 5. Recognition

Implement:
- RegexRecognizer
- DictionaryRecognizer
- OnnxNerRecognizer

Entity categories:
- Person
- IdCard
- Phone
- BankCard
- CreditCode
- Address
- Company
- Organization

Use deterministic entity merging and overlap resolution.

All NER models and tokenizers must be local files.

Model licenses must explicitly permit commercial distribution and offline use before bundling.

## 6. Masking

Implement configurable strategies:
- PreserveEnds
- Initials
- InitialsAndSuffix
- Wildcard
- HierarchicalAddress
- DictionaryMapping

Examples:
- 中国人民银行 -> Z*银行
- 张三 -> Z*
- 13812345678 -> 138****5678
- 510101199001011234 -> 510***********1234

Use local Pinyin conversion for Chinese initials.

Use longest-match suffix recognition.

Maintain consistent mappings within a batch.

Never use masked output as the identity key of an entity.

## 7. Security

All application entry points must initialize strict offline mode.

Do not include networking capabilities in the application architecture.

Disable OfficeCLI auto-update.

Do not load remote URLs as models or dictionaries.

Do not log original sensitive text.

Do not write original entity mappings into normal reports.

Perform network-isolation testing in CI.

## 8. Pipeline

Implement:
1. File discovery.
2. Format validation.
3. Document extraction.
4. Logical text mapping.
5. Regex recognition.
6. Dictionary recognition.
7. NER recognition.
8. Entity merging.
9. Mask planning.
10. Mapping consistency.
11. OOXML modification.
12. OfficeCLI validation.
13. Second-pass sensitive information scanning.
14. Atomic output commit.
15. Audit report generation.

Incomplete coverage must never be reported as a successful complete sanitization.

## 9. CLI

Implement:
- process
- scan
- validate
- policy
- models
- dictionary
- doctor
- version

Support recursive batch processing, configurable output directories and JSON reports.

## 10. GUI

Use egui/eframe.

Pages:
- Home
- Task Center
- Masking Policies
- Dictionary
- Settings

GUI must remain responsive during batch processing.

GUI must use the same pipeline as CLI.

## 11. Development Rules

- Use Cargo Workspace.
- Commit Cargo.lock.
- Use offline-compatible dependencies.
- Keep module boundaries clear.
- No giant source files.
- No hardcoded machine-specific paths.
- No network downloads in build or runtime.
- Unit-test every masking strategy.
- Integration-test all three Office formats.
- Test corrupted and unsupported Office documents.
- Test cross-run text replacement.
- Test original file integrity.
- Test network isolation.

## 12. Development Execution

Execute milestones in this order:

M0: Project initialization and technical validation.

M1: Core recognition and masking engine.

M2: Local ONNX NER.

M3: DOCX/XLSX/PPTX adapters and batch pipeline.

M4: Desktop GUI.

M5: Security validation and packaging.

Do not skip milestones.

At the end of each milestone:
1. Run all relevant tests.
2. Update documentation.
3. Report completed tasks.
4. Report known limitations.
5. Identify the next milestone.
6. Do not silently mark incomplete features as completed.

Start with M0 only. Do not implement the entire product in one pass.

---

## 16\. 实际开发时，我建议特别关注的五个风险

| 风险 | 影响 | 应对措施 |
|--------|--------|--------|
| OfficeCLI 输出结构变化 | 读取和定位失效 | 固定版本、适配器隔离、回归测试 |
| 中文 NER 漏识别 | 敏感信息泄漏 | NER + 词典 + 正则，多轮扫描 |
| 跨 Run 替换破坏格式 | 文档显示异常 | 原生 OOXML 精确修改 |
| 隐藏内容未处理 | 脱敏不完整 | 部件清单、覆盖率和失败状态 |
| 离线构建仍依赖下载 | 不能部署在隔离环境 | Cargo vendor、模型和运行库随包 |

我还建议在输出报告中引入三个状态：

- `PASS`：支持范围内全部验证通过。
- `WARNING`：发现不确定内容，或存在需要注意的格式变化。
- `INCOMPLETE`：存在未处理的敏感内容载体、解析失败或无法完成验证。

不能把 `WARNING` 和 `INCOMPLETE` 混为一谈。

---

## 17\. 最终开发策略

我对这个项目的建议是：

**先把 M0 和 M1 做出来，不要急着开发 GUI。**

尤其是 M0，我认为有三个必须先验证的技术问题：

1. OfficeCLI 是否能提供足够精确的 DOCX、XLSX、PPTX 文本结构信息。
2. 原生 OOXML 是否能够在跨 Run 修改之后完整保留原始文档结构。
3. ONNX 中文 NER 是否能够在不联网的情况下，以合理的 CPU 性能识别目标实体。

这三个问题通过之后，整个项目的技术风险就会下降很多。

我建议第一个可运行版本先达到以下目标：

(第一个可交付版本)

**Offline Redactor CLI 0.1**

- 输入一批 DOCX、XLSX、PPTX。
- 自动识别人名、证件、手机号、地址、公司和机构。
- 使用通配符策略脱敏。
- 原文件不修改。
- 自动输出脱敏文件。
- 自动生成报告。
- 完全断网运行。
- 支持二次扫描和完整性验证。

随后再将这个稳定的 Pipeline 接入 egui，形成桌面产品。

**最后一个工程建议：** 仓库中应当把 `SECURITY.md`、`OOXML_SUPPORT.md` 和 `MODEL_LICENSES.md` 当成正式交付文件，而不是普通说明文档。对于这种处理合同、财务报表和企业档案的软件，能够说明哪些数据被处理、哪些数据没有被处理、是否发生过网络通信，与脱敏算法本身同样重要。

参考资料：

- OfficeCLI 官方仓库及安装、批处理说明
- OfficeCLI 文档结构与支持对象
- OfficeCLI 命令和运行模式
- Rust ONNX Runtime
- egui 官方文档

## Response:
12/15/2026, 10:16:46 AM · gpt-6

> **Searched 2 websites**
>
> 
>
> Worked for 12s

完全可以，而且结合你这个项目的目标，我现在反而更倾向于：**不要把 OfficeCLI 作为外部程序依赖，而是把它的 Office 文档处理能力吸收进 Offline Redactor，最终形成一个独立的 Rust 软件。**

这会比之前设计的「Rust 主程序 + OfficeCLI 外部二进制」更符合你的长期目标：

- 不依赖第三方 CLI 进程。
- 不需要维护 OfficeCLI 的安装、版本和运行环境。
- 不需要通过命令行传递文档内容。
- 能直接访问 Office 文档的底层结构。
- 能把脱敏所需的文本偏移、XML 节点定位和修改能力统一设计。
- 可以裁剪掉 OfficeCLI 中不需要的功能，减少软件体积和攻击面。

而且有一个值得注意的发现：OfficeCLI 官方项目使用 **C\#/.NET 10**，采用自包含二进制发布，许可证为 Apache-2.0。\[[OfficeCLI/README.md at main · iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI/blob/main/README.md?utm_source=chatgpt.com); [GitHub - iOfficeAI/OfficeCLI: OfficeCLI is the first and best Office suite purpose-built for AI agents to read, edit, and automate Word, Excel, and PowerPoint files. Free, open-source, single binary, no Office installation required.](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com); [OfficeCLI/LICENSE at main · iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCli/blob/main/LICENSE?utm_source=chatgpt.com)\]

因此，实际上有两条不同的路线：

1. Fork 官方 C\# 源代码，直接裁剪、修改和集成。
2. 将所需能力移植到 Rust，形成真正的 Rust 原生实现。

我更推荐第二条，但不建议把整个 OfficeCLI 从头到尾翻译一遍。

## 1\. 三种实现路线比较

| 方案 | 实现方式 | 优点 | 缺点 |
|--------|--------|--------|--------|
| A. 外部依赖 | Rust 调用 OfficeCLI | 最快 | 需要维护外部进程 |
| B. C\# 源码集成 | Fork 后裁剪 OfficeCLI | 能最大程度复用原代码 | 引入 .NET 运行环境或互操作 |
| C. Rust 移植 | 将必要能力移植到 Rust | 原生集成、可控、便于长期维护 | 初期开发量较大 |

(推荐) **C：Rust 原生移植 + 必要的算法和数据结构复用。**

尤其是你的 GUI 已经计划使用 egui，CLI 也使用 Rust。如果文档引擎也统一使用 Rust，整个软件就可以形成一个真正独立的 Rust Workspace。

## 2\. 我建议从 OfficeCLI 中移植哪些能力？

OfficeCLI 的功能范围很大，包含文档创建、渲染、DOM 操作、公式计算、图表、SmartArt、批处理、MCP 等。官方 README 展示了三种操作层次：语义视图、DOM 操作、Raw XML。\[[GitHub - iOfficeAI/OfficeCLI: OfficeCLI is the first and best Office suite purpose-built for AI agents to read, edit, and automate Word, Excel, and PowerPoint files. Free, open-source, single binary, no Office installation required.](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com)\]

但 Offline Redactor 不需要完整复制这些能力。

我们真正需要的是它的 Office 文档底层处理能力。

## OfficeCLI 功能移植矩阵

**OOXML ZIP 包处理** (完整移植)

打开、读取、修改、保存 DOCX/XLSX/PPTX 内部部件。

---

**XML DOM 与 XPath** (按需移植)

节点解析、路径定位、命名空间、文本节点操作。

---

**文档文本提取** (重点移植)

正文、表格、单元格、Shape、备注、批注等。

---

**文本偏移映射** (重点增强)

逻辑文本位置映射到实际 XML 节点及字符范围。

---

**文档修改与保存** (重点移植)

跨 Run 替换、格式保留、增量写回。

---

**文档结构验证** (重点移植)

ZIP 完整性、XML 合法性、OOXML 结构验证。

---

**Office 渲染引擎** (暂不移植)

脱敏不依赖完整 HTML/PNG 渲染能力。

---

**Excel 公式计算引擎** (暂不移植)

首版不需要重新计算公式。

---

**MCP / Agent / Skill** (不移植)

不符合本产品的独立离线桌面工具定位。

这样做有一个很大的好处：

我们不是在 Rust 中重新实现一个 Office 自动化平台，而是在实现一个**专门面向敏感信息识别和精确修改的 Office 文档引擎**。

### 2.1 一个值得研究的现有项目

我在检索时还发现了一个项目：

OfficeCLI-rust，仓库地址：

[RainLib/OfficeCli-rust](https://github.com/RainLib/OfficeCli-rust?utm_source=chatgpt.com)

它是社区开发的 Rust 重写版本，README 声称实现了 DOCX、XLSX、PPTX 的读取、修改、文本偏移映射，并且追求与 C\# 上游的命令级兼容。\[[GitHub - RainLib/OfficeCLI-rust: A pure-Rust CLI for AI agents to create, read, modify, and render Office documents and PDFs and markdown](https://github.com/RainLib/OfficeCli-rust?utm_source=chatgpt.com)\]

这个项目值得作为技术参考，但我不建议未经审计就直接作为 Offline Redactor 的核心依赖。

建议重点检查：

- `TextOffsetMap` 的实现。
- DOCX 跨 Run 文本映射。
- XLSX Shared Strings 的处理。
- PPTX Shape 文本的定位。
- OOXML 保存时的格式保留。
- 测试用例覆盖程度。
- 源码许可证和第三方依赖许可证。
- 与官方项目的实际代码和功能对应关系。

它可以帮助我们缩短技术验证时间，但最终核心代码仍然应该由自己的 Workspace 管理。

---

## 3\. Rust 原生 Office 引擎的重新设计

我建议将原来设计中的 `redactor-office` 拆成独立的三个层次。

## Redactor Office Engine

**office-engine**

统一 Office 文档接口

**docx-engine**

Word

**xlsx-engine**

Excel

**pptx-engine**

PowerPoint

**ooxml-core**

ZIP / XML / Relationships / Part Registry

**text-mapping-engine**

TextOffsetMap / SourceAnchor / Run Mapping

### 3.1 推荐 Rust 依赖

| 依赖 | 用途 |
|--------|--------|
| `zip` | OOXML 文件包 |
| `quick-xml` | XML 读取和写入 |
| `roxmltree` | XML DOM 只读解析 |
| `sxd-xpath` | XPath 查询（先验证命名空间和 XPath 需求） |
| `encoding_rs` | 编码处理 |
| `regex` | 文本规则 |
| `serde` | 数据结构 |
| `thiserror` | 错误管理 |
| `sha2` | 文件校验 |
| `tempfile` | 临时文件 |
| `rayon` | 并行文本处理 |

一个特别重要的建议：

**不要直接把 OOXML 的每一个 XML 节点都转换成自定义 Rust DOM 对象。**

可以使用：

- 只读阶段：快速解析，建立必要的节点索引。
- 修改阶段：只解析需要修改的 XML 部件。
- 保存阶段：仅替换发生修改的 ZIP 部件。

这样可以避免大量内存复制，并且尽可能保留原始格式。

### 3.2 核心接口

建议定义：

```rust
pub trait OfficeDocument {
    fn open(path: &std::path::Path) -> Result<Self>
    where
        Self: Sized;

    fn extract_text(
        &self,
        options: &ExtractOptions,
    ) -> Result<Vec<TextBlock>>;

    fn apply_replacements(
        &mut self,
        replacements: &[TextReplacement],
    ) -> Result<ApplyReport>;

    fn validate(&self) -> Result<ValidationReport>;

    fn save(
        &mut self,
        output: &std::path::Path,
    ) -> Result<()>;
}
```

统一文本映射：

```rust
pub struct TextOffsetMap {
    pub logical_text: String,
    pub segments: Vec<TextSegment>,
}

pub struct TextSegment {
    pub logical_start: usize,
    pub logical_end: usize,

    pub part_name: String,
    pub node_id: String,

    pub source_start: usize,
    pub source_end: usize,
}
```

这个结构是整个脱敏系统的核心。

例如：

```text
原始 XML：

Run 1: 中国人民
Run 2: 银行

逻辑文本：

中国人民银行

映射：

0..12 -> Run 1
12..18 -> Run 2

识别：

0..18 -> 中国人民银行

替换：

Z*银行
```

后续 NER、词典和规则识别全部只处理 `logical_text`，不需要了解 XML 结构。

这会显著降低三个 Office 格式之间的耦合。

## 4\. 修改后的仓库结构

我建议不再保留 `officecli/`，也不再设置外部 OfficeCLI Adapter。

直接将 Office 引擎作为自己的核心模块：

```text
offline-redactor/
│
├── Cargo.toml
├── Cargo.lock
│
├── apps/
│   ├── redactor-cli/
│   └── redactor-desktop/
│
├── crates/
│   ├── redactor-core/
│   │
│   ├── office-engine/
│   │   ├── src/
│   │   ├── document.rs
│   │   └── registry.rs
│   │
│   ├── ooxml-core/
│   │   ├── package.rs
│   │   ├── xml_reader.rs
│   │   ├── xml_writer.rs
│   │   ├── relationships.rs
│   │   ├── content_types.rs
│   │   └── validation.rs
│   │
│   ├── docx-engine/
│   │   ├── document.rs
│   │   ├── paragraphs.rs
│   │   ├── runs.rs
│   │   ├── tables.rs
│   │   ├── headers.rs
│   │   ├── comments.rs
│   │   └── revisions.rs
│   │
│   ├── xlsx-engine/
│   │   ├── workbook.rs
│   │   ├── worksheets.rs
│   │   ├── cells.rs
│   │   ├── shared_strings.rs
│   │   ├── comments.rs
│   │   └── drawings.rs
│   │
│   ├── pptx-engine/
│   │   ├── presentation.rs
│   │   ├── slides.rs
│   │   ├── shapes.rs
│   │   ├── tables.rs
│   │   ├── notes.rs
│   │   └── charts.rs
│   │
│   ├── text-mapping-engine/
│   │   ├── text_map.rs
│   │   ├── segment.rs
│   │   ├── offset.rs
│   │   └── replacement.rs
│   │
│   ├── redactor-recognition/
│   ├── redactor-onnx/
│   ├── redactor-pipeline/
│   ├── redactor-security/
│   └── redactor-config/
│
├── assets/
│   ├── models/
│   ├── dictionaries/
│   └── policies/
│
├── tests/
│   ├── office/
│   │   ├── docx/
│   │   ├── xlsx/
│   │   └── pptx/
│   ├── text-mapping/
│   ├── recognition/
│   └── offline/
│
├── docs/
│   ├── ARCHITECTURE.md
│   ├── OOXML_SUPPORT.md
│   ├── SECURITY.md
│   ├── LICENSES.md
│   └── DEVELOPMENT.md
│
└── packaging/
    ├── windows/
    ├── macos/
    └── linux/
```

## 5\. 关于直接翻写 OfficeCLI 源码的许可证问题

这里需要区分两种情况。

**直接修改和移植官方代码：**

OfficeCLI 官方仓库声明使用 Apache License 2.0。该许可证允许复制、修改、分发和商业使用衍生作品，但需要履行许可证规定的义务。\[[OfficeCLI/README.md at main · iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI/blob/main/README.md?utm_source=chatgpt.com); [OfficeCLI/LICENSE at main · iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCli/blob/main/LICENSE?utm_source=chatgpt.com)\]

主要包括：

- 保留适用的版权声明。
- 随发行版本提供 Apache-2.0 许可证文本。
- 如果原项目包含 NOTICE 文件，按照许可证要求保留适用声明。
- 对修改过的文件作适当修改说明。
- 不将上游商标或品牌当成自己获得的商标授权。
- 检查被移植代码涉及的第三方依赖许可证。

**独立重新实现：**

如果根据公开的 OOXML 标准和公开接口重新设计数据结构、算法和代码，不直接复制受版权保护的源代码，通常更有利于形成独立代码库。

我的建议是采用混合策略：

1. 可以复用的通用算法和数据结构，在 Apache-2.0 条款允许的范围内移植。
2. 文档结构解析优先参考 OfficeCLI 的实现。
3. 针对脱敏需求重新设计 TextOffsetMap 和 Replacement。
4. 对需要特殊处理的 OOXML 部件自行实现。
5. 每个移植文件记录来源和许可证。

这样既能利用 OfficeCLI 的工程积累，又能建立自己可控的代码资产。

---

## 6\. 重新规划开发里程碑

原来的 M0～M5 需要调整。

现在应该把 Office 引擎移植提前，并且先不开发 GUI。

## 新开发路线

1. **M0：源码研究和技术选型**
   
   - 克隆 OfficeCLI 官方源码。
   - 分析 DOCX/XLSX/PPTX 的核心实现。
   - 分析社区 Rust 版本。
   - 对比文本偏移映射。
   - 确定可移植模块和许可证。
   - 建立功能对应表。
   
   交付：Office Engine 移植设计文档。
2. **M1：OOXML Core**
   
   - ZIP 包读取和写入。
   - XML 解析。
   - Relationship 管理。
   - Content Types。
   - XML 部件注册。
   - 完整性验证。
   
   交付：纯 Rust Office 包处理库。
3. **M2：三个 Office Engine**
   
   - DOCX 文本提取和修改。
   - XLSX 工作表和单元格提取、修改。
   - PPTX 幻灯片和 Shape 提取、修改。
   - 跨 Run 文本映射。
   - 格式保留测试。
   
   交付：独立 Rust Office 文档引擎。
4. **M3：脱敏引擎**
   
   - Regex。
   - 中文词典。
   - NER。
   - 拼音首字母。
   - 掩码策略。
   - 一致性映射。
   - 批量处理。
   
   交付：Office CLI 脱敏版本。
5. **M4：安全和 GUI**
   
   - 完全离线验证。
   - egui 界面。
   - 任务中心。
   - 配置管理。
   - 结果报告。
   
   交付：桌面版。
6. **M5：发行**
   
   - Windows/macOS/Linux。
   - 模型和运行时打包。
   - 安装包。
   - 回归测试。
   - 文档及许可证。
   
   交付：Offline Redactor 1.0。

## 7\. 我建议额外增加一个工程原则：不要追求 OfficeCLI 功能对等

这点非常重要。

如果目标是完整复刻 OfficeCLI，就意味着你需要重新处理：

- Word 完整样式和排版。
- Excel 350 多种公式。
- PowerPoint 图表、动画和 SmartArt。
- Office 渲染。
- 各种复杂关系和兼容性问题。

这些对脱敏软件而言没有必要。

我们应该追求的是：

**文档内容覆盖率、脱敏准确性、格式保留率和文件完整性，而不是 Office 自动化功能数量。**

建议设立以下三个技术指标：

| 指标 | 首版目标 |
|--------|--------|
| 支持范围内文本提取覆盖率 | 100% |
| 支持范围内脱敏替换正确率 | 100% |
| 未修改 XML 部件字节保持率 | 100% |

这里的 100% 指经过明确界定的 V1 支持范围，不代表所有 Office 扩展和嵌入对象都能被处理。对不支持的内容必须检测并标记 `INCOMPLETE`。

---

## 8\. 最终建议：先做一个源码移植审计任务

我建议不要立即让 Codex 开始写 Office 引擎，而是先让它研究两个仓库：

- 官方：[iOfficeAI/OfficeCLI](https://github.com/iOfficeAI/OfficeCLI?utm_source=chatgpt.com)
- Rust 参考实现：[RainLib/OfficeCli-rust](https://github.com/RainLib/OfficeCli-rust?utm_source=chatgpt.com)

然后输出一份 `OFFICE_ENGINE_PORTING_PLAN.md`。

给 Codex 的第一条指令可以是：

**standard: **

请对 Offline Redactor 项目进行 OfficeCLI 源码移植可行性研究。

研究对象：

1. https://github.com/iOfficeAI/OfficeCLI
2. https://github.com/RainLib/OfficeCli-rust

目标：

将 Offline Redactor 所需的 Office 文档处理能力整合为纯 Rust 原生模块，不依赖外部 OfficeCLI 进程，不依赖 .NET 运行时。

本阶段只进行研究，不开始正式移植。

重点分析：

1. 官方 OfficeCLI 的 DOCX、XLSX、PPTX 处理架构。
2. ZIP/OOXML 包处理机制。
3. XML DOM、XPath、Relationship 和 Content Types。
4. 三种格式的文本提取实现。
5. TextOffsetMap 和跨 Run 文本定位。
6. 文本修改及 XML 保存机制。
7. Office 文档完整性验证。
8. 社区 Rust 版本的代码结构、成熟度和许可证。
9. Apache-2.0 源码移植的合规要求。
10. 哪些模块值得移植，哪些模块应重新实现。

请输出：

- OFFICE_ENGINE_PORTING_PLAN.md
- OFFICECLI_FEATURE_MATRIX.md
- OOXML_MODULE_DESIGN.md
- LICENSE_AUDIT.md
- RUST_DEPENDENCY_PLAN.md
- OFFICE_ENGINE_TEST_PLAN.md

特别要求：

不要复制整个 OfficeCLI。
不要引入外部 OfficeCLI 二进制。
不要引入 .NET 运行时。
不要依赖联网模型或在线服务。
不要为了兼容 OfficeCLI 命令而保留不需要的功能。

最终目标是构建一个独立的 Rust Office 文档处理引擎，专门服务于 Offline Redactor。

**我的最终判断：值得做，而且应该从项目第一天就按这个方向设计。**

你最终得到的不是一个依赖 OfficeCLI 的脱敏工具，而是一套自主可控的 Rust Office 文档处理引擎，加上中文 NER 和自动脱敏系统。将来即使你要增加 PDF、邮件、HTML、CSV 等格式，也可以继续复用同一套识别、掩码和批量处理核心。



---
Powered by [ChatGPT Exporter](https://www.chatgptexporter.com)