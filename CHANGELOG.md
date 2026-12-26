# 发布记录

## Alpha · 内测版

编号按构建先后补录。版本列省略共同前缀 `v2.4.3-`。哈希列为内层安装包 SHA-256 的前 12 位，完整性校验请使用完整摘要。

| 构建 | 日期 | 版本 / versionCode | 主要变更 | 安装包摘要 |
| --- | --- | --- | --- | --- |
| Alpha.7（本地） | 2026-12-26 | pjx.1 / 154 | PPS 内核限流、同值投票及高功率累计时间 | `081e5dca2289` |
| [Alpha.6](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v2.4.3-pjx.1) | 2026-12-26 | pjx.1 / 154 | PPS 独立恒压门限、总线电压抗抖、实时功率监测 | `6743021a734b` |
| [Alpha.5](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/download/v2.4.3-pjx.1/Archive-Alpha.5-pjx.1.zip) | 2026-12-26 | pjx.1 / 154 | 可选延伸至 90% 前，新增电池端功率仿真 | `a2a9dec5954a` |
| [Alpha.4](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/download/v2.4.3-pjx.1/Archive-Alpha.4-pjx.1.zip) | 2026-12-26 | pjx.1 / 154 | 恢复窗口扩展至 85% 前，统一滚动测试版本号 | `08c39cb921b6` |
| [Alpha.3](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/download/v2.4.3-pjx.1/Archive-Alpha.3-pjx.3.zip) | 2026-12-26 | pjx.3 / 156 | 新增稳功率与低于 75% 的短时降档恢复 | `0c004fe2ad5c` |
| [Alpha.2](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/download/v2.4.3-pjx.1/Archive-Alpha.2-pjx.2.zip) | 2026-12-25 | pjx.2 / 155 | 新增可选快速爬升与事件日志 | `6e9826633a22` |
| [Alpha.1](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/download/v2.4.3-pjx.1/Archive-Alpha.1-pjx.1.zip) | 2026-12-25 | pjx.1 / 154 | 集成 PPS 动态加载、启动回读和失败保护 | `6a836a0f79a9` |

历史归档供复现与比较。请先解压 Archive 文件，再用内附的校验清单核对原安装包及配套源码。不要直接安装外层归档。历史文件保留构建时的说明与版本号，当前支持范围以 [README](README.md) 为准。

## Beta · 公测版

尚未发布。

## RC · Release Candidate · 候选版

尚未发布。

## Stable · 正式版

尚未发布。
