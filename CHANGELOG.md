# 发布记录

## Alpan.10 · 160

修复旧版 PPS 已激活时覆盖安装失败的问题。安装预检会核验当前模块的本次开机记录、内核回读、驱动匹配与新包完整性。重启后新版须重新通过激活校验。覆盖升级仍重新生成并验证设备配置，保留历史日志。KernelSU 安装页和模块列表显示二改作者 dt020932-byte，上游署名和许可保留在随包文档中。

## Alpan.9 · 159

相较 Alpan.8，本版新装和覆盖升级均默认关闭 PPS 性能档，并将一键档改为可开关。首页功率图表完善平坦数据处理，功率明确标注为电池包侧净功率。内核协议顺序调整为 PPS > UFCS > SVOOC。修复 PPS 下 adapter_power 短暂为 0、CPA 仍有有效功率时误释放控制的问题；CPA 读数无效时仍退出控制。覆盖升级重新生成设备配置，保留历史日志。配置生成或安全校验失败时会中止安装。尚待 PJX110 实机验证。


## Alpan.8 · 158

相较 Alpan.7，新增 PPS 性能档，可在新装或重置后于自动标定成功时启用，也可拔线后从调参页一键应用。首页新增 PPS 诊断总览与退出诊断信息。电流上限没有提高。尚未完成实机验证。

## Alpan · Test Releases

日期为原版日期，摘要为安装包 SHA-256 前 12 位。Alpan.1 至 Alpan.6 按历史源码重新编号编译。

| Build | Date | Version / versionCode | Changes vs previous release | Package SHA-256 |
| --- | --- | --- | --- | --- |
| [Alpan.10](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.10) | 2026-12-27 | v1.0.0-alpha.10 / 160 | 修复旧版 PPS 已激活时的覆盖安装预检，更新 KernelSU 模块作者 | `a340eb0512c4` |
| [Alpan.9](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.9) | 2026-12-27 | v1.0.0-alpha.9 / 159 | 覆盖升级重置配置，性能档默认关闭且可切换。优化首页功率图表，调整协议优先级，修复 PPS 功率读数短暂归零时误退出 | `50df8fdddd08` |
| [Alpan.8](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.8) | 2026-12-26 | v1.0.0-alpha.8 / 158 | 新增 PPS 性能档、首页诊断总览和退出诊断；支持新装标定后自动启用及拔线后一键应用 | 727bfce3802a |
| [Alpan.7](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.7) | 2026-12-26 | v1.0.0-alpha.7 / 157 | 相较 Alpan.6，新增内核限流与同值投票读数，并显示电池功率达到 42 W、45 W 的累计时间；没有提高电流上限 | `85ecd82a3b54` |
| [Alpan.6](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.6) | 2026-12-26 | v1.0.0-alpha.6 / 156 | 相较 Alpan.5，增加独立 PPS 恒压电量门限、总线电压抗抖和实时电池功率监测 | `3a1fbe1fb4ac` |
| [Alpan.5](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.5) | 2026-12-26 | v1.0.0-alpha.5 / 155 | 相较 Alpan.4，可选将 PPS 快速恢复窗口延长至 90%（默认仍为 85%），并加入电池端功率仿真 | `ec3577881fd0` |
| [Alpan.4](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.4) | 2026-12-26 | v1.0.0-alpha.4 / 154 | 相较 Alpan.3，将 PPS 短时降档后的快速恢复窗口从 75% 扩展至 85% | `6a4730543371` |
| [Alpan.3](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.3) | 2026-12-26 | v1.0.0-alpha.3 / 153 | 相较 Alpan.2，新增 PPS 稳功率控制及电量低于 75% 时的短时降档恢复 | `7ebfd2486cb9` |
| [Alpan.2](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.2) | 2026-12-25 | v1.0.0-alpha.2 / 152 | 相较 Alpan.1，新增可选 PPS 快速爬升和控制事件日志 | `479fbe07fdf7` |
| [Alpan.1](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.1) | 2026-12-25 | v1.0.0-alpha.1 / 151 | 首个整合测试版，加入 PPS 动态加载、启动回读和失败保护 | `1bbc9ecd9df3` |

每个已发布测试版均有独立预发布页。点击版本号下载对应的安装包、配套源码和 SHA-256 校验清单。

## Beta · Public Beta

### Beta.1 · 161

[下载 Beta.1](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-beta.1) · 2026-12-27 · 安装包 SHA-256 前 12 位：`442a0fd487e0`。

- 优化低电量 PPS 快速爬升。已启用快速爬升时，控制器在电流稳定于目标附近、其他保护条件允许的情况下，可以提前发出下一档电流请求。电流上限仍是 5000 mA。
- 调参页单独显示已保存的性能档状态。插线、读取失败或存在未保存修改时禁止一键切换。新装和覆盖升级默认关闭性能档。
- 通过本地测试、ARM64 模拟安装与 WebUI 浏览器测试。约 60% 时 PPS 掉至 5 V 仍待实机分析，原有掉压保护继续生效。

## RC · Release Candidate

尚未发布。

## Stable · Stable Release

尚未发布。
