# 伏流 · VoltFlow · PJX110 PPS 55 W 与恒压充电控制

> 伏流使用独立 ID `voltflow_pjx110`。首次迁移请备份配置、卸载旧 cvchg 和独立 PPS 模块，拔线重启后再安装。仅同 ID 升级可保留配置。

**PJX110-PPS-KSU + op13-cvchg** · KernelSU 非官方整合测试版 · `v1.0.0-alpha.4`

一个模块完成两步：开机后先在内存中启用 PPS 55W 档位，确认生效后，再启动 cvchg 的恒压与温控服务。无需另装 PPS 模块，不刷写 DTBO，不改写原厂充电驱动文件。

**[下载测试版](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.4)** · [安装与恢复](产物/cvchg/PJX110.md) · [构建说明](BUILD-PJX110.md) · [上游与许可](#上游与许可)

历史内测版 v1.0.0-alpha.4（versionCode=154）。请核对本版的 SHA-256 校验清单。

> [!WARNING]
> **整合版尚未在手机上验证。** 实际内核加载、协议协商、功率和温升仍需实机确认。修改内核充电路径可能导致重启、过热或硬件损坏。先备份数据，确认会使用 KernelSU 安全模式；首次测试请全程看护。

## PPS 稳功率（测试）

拔线后进入 WebUI → 调参 → PPS 封顶下方的「PPS 稳功率」。填 `40` 尝试让总线请求接近 40 W，填 `55` 尽量用足现有电流额度，填 `0` 关闭（默认）。保存后插线。两个 PPS 选项相互独立。电压、协议和温控仍会限制实际功率，恒压后段继续降流。详见[使用说明](产物/cvchg/PJX110.md)。

短暂降档的恢复窗口延长到电量低于 85%（若 `SOC_CV_ONLY` 更低则提前结束）。仍按电压、温度和传感器反馈判断，不延后恒压保护。**85% 进入 CV_ONLY 不代表立即降流**：电压仍有余量时，控制器可维持已有电流请求。

下表使用双串替代模型，比较稳功率关闭与设为 55 W。模拟充电器在第 60 秒从 55 W 档降到 33 W 档，再恢复。统计恢复后到第 180 秒之间的高功率时长。这些数据不能预测真机表现。

| 起始电量与模拟条件 | ≥40 W 累计时长（关 → 开） |
| --- | --- |
| 30%，降档 8 秒 | 27 → 108 秒 |
| 78%，22 mΩ，降档 4 秒 | 47 → 103 秒 |
| 78%，30 mΩ，降档 4 秒 | 电压余量不足，曲线不变 |

在 78% 起充、22 mΩ、无降档的模拟中，两种设置的功率曲线相同。跨过 85% 时单芯 4420 mV，电流请求保持 5000 mA；之后正常降流并结束充电。

## PPS 快速爬升（测试）

默认关闭。拔线后进入 WebUI → 调参 → 快充协议，打开「PPS 快速爬升（测试）」并保存。重新插线，确认协议为 PPS。电量 10%–59%、电池温度 ≥22°C 且 <38°C 时，如果电压、温控和电流反馈满足条件，升流等待可由约 2 秒缩到约 1 秒。日志中的 `PPS_FAST_RAMP soc=` 表示一次提前升流请求。关闭开关并保存即可恢复普通节奏。原有 cvchg 温区调整与壳温注入机制仍存在，温控与原厂有差异。

在双串电池替代模型中，从接管到估算电流达到 4 A，响应最快的一组用时从 5 秒降到 3 秒，另外两组分别保持 5 秒和 6 秒。该模拟只用于比较控制策略，不能预测 PJX110 的总充电时间。

## 安装前核对

| 项目 | 要求 |
| --- | --- |
| 设备 | 一加 Ace 3 Pro，型号 `PJX110`，代号 `corvette`，已通过 KernelSU 获取 root |
| 内核 | `6.1-android14-11-4k`，4 KiB 页；cvchg 上游将此 KMI 列为实验性 |
| 固件 | 保留当前固件的原厂 DTBO，充电驱动 SHA-256 必须命中[适配表](产物/cvchg/pps/zeroflash_profiles.tsv) |
| 配件 | 测试 55W 档位需支持 11 V / 5 A PPS 的充电器和带 E-Marker 的 5 A 线材 |

适配表包含 ColorOS 15、16、17 的 21 条记录。PPS 上游仅将 `PJX110_16.0.2.400` 标为实机测试过。系统版本相同也可能使用不同的驱动，请以安装预检为准。

## 下载与安装

| 配套文件 | 用途 |
| --- | --- |
| `VoltFlow-PJX110-v1.0.0-alpha.4.zip` | **在 KernelSU 中安装这个 ZIP** |
| `PJX110-SHA256SUMS.txt` | 校验安装包与配套源码包 |
| `VoltFlow-PJX110-v1.0.0-alpha.4-source.zip` | 配套源码、许可证和两个上游 `.ko` 文件，供复建使用 |

1. 备份原 `cvchg.conf`。若用过 PPS 刷分区模式，先按 [PPS 上游说明](https://github.com/qimaoww/PJX110-PPS-KSU) 恢复当前固件的原厂 DTBO。
2. 卸载独立的 `PJX110_PPS_KSU`，禁用其他充电、温控或协议修改模块，拔掉 USB 线并重启。
3. 用 KernelSU 安装上表中的模块 ZIP。请先备份并卸载旧 cvchg，拔线重启后再安装。新 ID 为 voltflow_pjx110，旧配置不会自动迁移。预检失败时请先排查原因，勿绕过检查。
4. 再次拔线重启。若带线启动，服务会等待拔线。先核对下方日志，确认启动顺序后再连接充电器。

## 如何确认生效

在 `/data/adb/modules/voltflow_pjx110/logs/cvchg.log` 中查找**本次启动**的两条记录，顺序应为：

```text
PPS55 ready: status=2 profile=55 boost=0 MAX_VOTER=5000
service start ...
```

`PPS55 ready` 表示内核已启用该档位。插线后，WebUI 显示 **PPS（类型 8）** 才表示充电器与手机已协商到 PPS。支持多协议的充电器仍可能优先走 UFCS 或 SuperVOOC。

本版关闭 Boost，`PPS_CAP_MAX` 默认 5000 mA，可设范围为 500–5000 mA。升级后若保留了旧配置，请检查 `PPS_ENABLE=1` 和电流上限。**55W 是档位上限**，实际功率随电量、温度、适配器与线材变化。

## 异常与恢复

- `PPS55 blocked`：预检未通过。查看同一行的原因，核对驱动、原厂 DTBO 和冲突模块。
- `PPS55 failed` 或出现 `.pps_pending`：停止测试，拔线、禁用模块并完整重启。保留失败标记以防重复加载，勿强行卸载运行中的内核模块。
- **异常发热、反复断充或重启**：立即拔线，在 KernelSU 中禁用或卸载模块，完整重启。无法正常开机时通过 KernelSU 安全模式禁用模块。仅关闭 WebUI 的 PPS 开关无法撤回本次开机的内核修改。

## 源码与构建

[pjx.rs](src/rust/pjx.rs) 负责驱动匹配、文件校验、动态加载和状态回读。[service.rs](src/rust/service.rs) 在启动 cvchg 前等待 USB 断开并检查 PPS 状态。安装预检见 [customize.sh](产物/cvchg/customize.sh)，测试见 [pjx_tests.rs](src/rust/pjx_tests.rs)。

从 [构建说明](BUILD-PJX110.md) 开始复建。Git 仓库和 GitHub 自动生成的 `Source code` 压缩包均不含两个 `.ko`，建议使用上表的配套源码包。分发模块时请保留对应源码、原作者署名和许可证。

## 上游与许可

| 上游与原作者 | 本版使用的部分 | 许可 |
| --- | --- | --- |
| [qimaoww/PJX110-PPS-KSU · v1.3.0-rc8](https://github.com/qimaoww/PJX110-PPS-KSU/tree/8c0120fb2211fd71c2aceb754c25b68b73e7bf09) · qimaoaa | PPS 运行时、适配表及[对应源码](third_party/PJX110-PPS-KSU/src/zeroflash) | [上游仓库 GPLv3](产物/cvchg/pps/LICENSE)；`pjx110_pps_runtime.c` 和 `module_meta.c` 单独标注 GPL-2.0-only |
| [aapplle/op13-cvchg · v2.4.3](https://github.com/aapplle/op13-cvchg/tree/34627d24079d2e8466cb7b657e7aed72b7443d56) · 枫落1911 | 恒压与温控、WebUI、内核助手 | [GPL-2.0-only](LICENSE)，Copyright (C) 2025-2026 aapplle |

沿用 cvchg 上游对 [mingzun09/op13-cvchg](https://github.com/mingzun09/op13-cvchg) 的架构致谢。本次整合在 cvchg 中新增 PPS 启动与失败保护，调整安装、配置、WebUI 和打包流程；Rust 改动沿用 GPL-2.0-only。两个内核模块独立加载，各组件保留原有许可。
