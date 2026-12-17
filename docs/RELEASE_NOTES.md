阿悟文件脱敏工具（AWU Redactor）v0.1.0

完全离线的 Office 文档批量脱敏工具：图形界面与命令行共用同一份 JSON 配置文件和同一套脱敏内核，同一配置下输出结果逐字节一致。

支持格式
- DOCX / XLSX / PPTX
- .doc / .xls 自动升级为 OOXML 后脱敏

安装包
- macOS arm64 / x64：AwuRedactor-<版本>-macos-<架构>.dmg，内含「阿悟文件脱敏工具.app」与命令行工具
- Windows x64 / arm64：AwuRedactor-<版本>-windows-<架构>-setup.exe 安装包与 portable.zip 便携版

重要说明
- 所有处理完全在本机进行，不包含任何网络请求。
- 安装包未配置 Apple Developer ID 签名 / Windows 代码签名，首次打开可能需要按安装说明放行。
- 本地 NER 模型因授权尚未闭合，暂不随安装包分发；未配置模型时，每个结果会如实标记为 INCOMPLETE，不会冒充完整脱敏。
- 命令行与图形界面使用同一配置文件（--config rules.json），使用同一配置时输出逐字节一致。
- 许可证：MIT。

夸克网盘目录下载：见仓库 Release 说明或阿悟工坊官网产品页。
