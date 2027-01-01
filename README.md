# VoltFlow · PJX110 PPS 55 W 与恒压充电控制

**一加 Ace 3 Pro** · KernelSU · ARM64 · **Beta.2** · `v1.0.0-beta.2`

**当前语言：简体中文** | [English](README_EN.md)

[下载 Beta.2](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-beta.2) · [Beta.2 更新说明](CHANGELOG.md#beta2--162) · [历史版本](CHANGELOG.md) · [安装与恢复](产物/cvchg/PJX110.md) · [源码构建](BUILD-PJX110.md) · [开源许可](#上游与许可)

本项目面向一加 Ace 3 Pro（PJX110），将 PJX110-PPS-KSU 的 PPS 运行时与 op13-cvchg 的恒压、温控和监测功能集成到一个 KernelSU 模块。启动时先验证充电驱动及内核文件，待 USB 断开后在内存中启用 PPS 55 W 档位，回读成功后启动 cvchg。无需另装 PPS 模块，保留原厂 DTBO。

> [!WARNING]
> 本项目由社区独立维护，未经一加官方认证。本项目的实机测试仅覆盖一加 Ace 3 Pro（PJX110）。Beta.2 调整了低电流起步时的 PPS 升流条件。断充原因尚未确认，恢复原厂充电前请保持模块禁用。内核修改、壳温注入和温区调整可能导致异常发热、重启或硬件损坏。请先备份配置并确认可进入 KernelSU 安全模式。首次测试须全程看护，出现异常立即拔线、禁用模块并完整重启。

Beta.2 仅保留一个充电设置开关「极速」，新装和覆盖安装默认开启。协议顺序为 PPS、UFCS、SVOOC。覆盖安装重置配置并保留日志。连续充电与高电量调整尚待真机验证，60% 附近的 PPS 断充原因仍待确认。

**Alpan.7** 在首页显示 PPS 总线电压、内核限流、同值投票及电池端达到 42 W 和 45 W 的累计时长。内核限流值不能用作实测电流。模块支持单独设置 PPS 恒压电量门限。开启稳功率后，控制器会过滤单次总线电压下探，电压回升或电流上限降低时立即收紧请求。

首页显示最近两分钟内的电池包净功率曲线，以及连续监测时长、时间加权均值和采样峰值。拔线、切换协议或采样中断超过 10 秒会重置统计。限流提示根据控制阶段和电流上限推算，详细事件可查诊断日志。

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
| `VoltFlow-PJX110-v1.0.0-beta.2.zip` | **在 KernelSU 中安装这个 ZIP** |
| `Beta.2-SHA256SUMS.txt` | 校验当前安装包与配套源码包 |
| `VoltFlow-PJX110-v1.0.0-beta.2-source.zip` | 配套源码、许可证和两个 `.ko` 文件，供复建使用 |

1. 备份原 `cvchg.conf`。若用过 PPS 刷分区模式，先按 [PPS 上游说明](https://github.com/qimaoww/PJX110-PPS-KSU) 恢复当前固件的原厂 DTBO。
2. 卸载独立的 `PJX110_PPS_KSU`，禁用其他充电、温控或协议修改模块，拔掉 USB 线并重启。
3. 用 KernelSU 安装上表中的模块 ZIP。已安装 VoltFlow 的用户可直接覆盖。安装器会按当前版本重新生成配置、保留历史日志。预检、配置生成或安全校验失败时会中止安装。
4. 再次拔线重启。若带线启动，服务会等待拔线。先核对下方日志，确认启动顺序后再连接充电器。

## 如何确认生效

在 `/data/adb/modules/voltflow_pjx110/logs/cvchg.log` 中查找**本次启动**的两条记录，顺序应为：

```text
PPS55 ready: status=2 profile=55 boost=0 MAX_VOTER=5000
service start ...
```

`PPS55 ready` 表示内核已启用该档位。插线后，WebUI 显示 **PPS（类型 8）** 才表示充电器与手机已协商到 PPS。支持多协议的充电器仍可能优先走 UFCS 或 SuperVOOC。

本版关闭 Boost，`PPS_CAP_MAX` 默认 5000 mA，可设范围为 500–5000 mA。**55W 是档位上限**，实际功率随电量、温度、适配器与线材变化。

## 极速与高电量充电

拔线后在「充电总览」切换「极速」，保存后重新插线。新装和覆盖安装默认开启。关闭时保留 PPS55 档位，恢复普通升流和通用恒压电量门限。要撤销内核修改，请在 KernelSU 禁用模块后拔线重启。运行日志、诊断包和会话记录仍可导出。

- 开启时使用 `PPS_FAST_RAMP=1`、`PPS_HOLD_W=55` 和 `PPS_SOC_CV_ONLY=90`，关闭时三项归零。通用门限仍是 85%。切换保留手动设置的电流上限。若安装前读到原厂 3000 mA，安装器按 PPS55 生成 5000 mA 的配置上限。启动仍须回读确认 5000 mA，实际请求还受协商和保护限制。
- 10%–59% 电流紧跟目标时最快约 0.5 秒升一档。60%–74% 沿用普通等待，跨过 60% 不会主动降流。75%–89% 采用小步升流，在电压平稳、有余量、电池温度 22°C 至低于 38°C、反馈跟上且没有限流时，可把约 2 秒的等待缩至约 1 秒。高阻、采样异常或接近恒压时不提前升流。90% 起进入仅恒压阶段，电压保护可更早介入。
- PJX110 的 PPS 单芯控流目标不超过 4440 mV。极速模式沿用 4400/4430 mV 的默认预警和收流门槛，保留预测制动和高压保护。内核仍使用 `profile=55 boost=0`，沿用原厂第三方 PPS 曲线。原有 cvchg 壳温注入和温区调整仍存在。
- 连续充电时，短于 15 秒的协议降档结束后，满足温度、采样和电压余量条件才恢复先前被截断的温控余量，目标电流仍通过闭环逐步恢复。75%–89% 电压平稳、采样未过期且实测电流紧跟目标时，抑制小负载引发的反复降流；电压达到 4435 mV、快速上升、进入仅恒压阶段或出现保护时退出。
- 首页显示电池包净功率。9 V × 5 A 的总线输入上限为 45 W，负载与转换损耗会降低电池端读数。55 W 为档位上限，无法保证高电量持续满功率。可在「诊断与日志」查看 PPS_FAST_RAMP、PPS_HOLD、CV_ONLY、PPS_INTERRUPTED 和 BUS_DROP。

## 异常与恢复

- `PPS55 blocked`：预检未通过。查看同一行的原因，核对驱动、原厂 DTBO 和冲突模块。
- `PPS55 failed` 或出现 `.pps_pending`：停止测试，拔线、禁用模块并完整重启。保留失败标记以防重复加载，勿强行卸载运行中的内核模块。
- **异常发热、反复断充或重启**：立即拔线，在 KernelSU 中禁用或卸载模块，完整重启。无法正常开机时通过 KernelSU 安全模式禁用模块。仅关闭极速无法撤回本次开机的内核修改。

## 技术栈与架构

| 层级 | 技术与实现 | 职责 |
| --- | --- | --- |
| 安装与启动 | KernelSU、Android Shell、[安装脚本](产物/cvchg/customize.sh) | 预检、冲突检测、启动和恢复 |
| 用户态服务 | Rust 2021、Cargo、AArch64 Linux musl | 读取设备状态、管理协议与硬件写入 |
| 充电控制 | [纯决策引擎](src/rust/control/engine.rs)、[PID](src/rust/control/pid.rs)、[温控](src/rust/control/thermal.rs) | 根据采样、协议限值及保护状态计算目标电流 |
| 内核组件 | C、[cvchg](src/cvchg.c)、[PPS 运行时](third_party/PJX110-PPS-KSU/src/zeroflash) | 两个独立加载的内核模块，分别提供充电辅助和 PPS 档位支持 |
| 管理界面 | [HTML、CSS、JavaScript](产物/cvchg/webroot) | 实时监测、配置和诊断 |
| 构建与测试 | Bash、Python、Clippy、[闭环仿真](src/rust/control/sim.rs)、[日志回放](src/rust/control/replay.rs) | 校验版本、控制策略和安装包结构 |

## 源码与构建

[pjx.rs](src/rust/pjx.rs) 负责驱动匹配、文件校验、动态加载和状态回读。[service.rs](src/rust/service.rs) 在启动 cvchg 前等待 USB 断开并检查 PPS 状态。安装预检见 [customize.sh](产物/cvchg/customize.sh)，测试见 [pjx_tests.rs](src/rust/pjx_tests.rs)。

从 [构建说明](BUILD-PJX110.md) 开始复建。Git 仓库和 GitHub 自动生成的 `Source code` 压缩包均不含两个 `.ko`，建议使用上表的配套源码包。分发模块时请保留对应源码、原作者署名和许可证。

## 反馈与贡献

请在 [Issues](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/issues) 提供构建编号、系统版本、内核 KMI、充电器型号、线材、协议、电量、总线电压、温度及复现步骤。注明功率读数来自 WebUI 还是 USB 功率计。上传日志前移除序列号、账号、设备标识和个人路径。

提交控制策略变更时，请附对应仿真或回放用例及测试结果。不要提交设备日志、本机环境配置或编译产物。

## 上游与许可

| 上游与原作者 | 本版使用的部分 | 许可 |
| --- | --- | --- |
| [qimaoww/PJX110-PPS-KSU · v1.3.0-rc8](https://github.com/qimaoww/PJX110-PPS-KSU/tree/8c0120fb2211fd71c2aceb754c25b68b73e7bf09) · qimaoaa | PPS 运行时、适配表及[对应源码](third_party/PJX110-PPS-KSU/src/zeroflash) | [上游仓库 GPLv3](产物/cvchg/pps/LICENSE)；`pjx110_pps_runtime.c` 和 `module_meta.c` 单独标注 GPL-2.0-only |
| [aapplle/op13-cvchg · v2.4.3](https://github.com/aapplle/op13-cvchg/tree/34627d24079d2e8466cb7b657e7aed72b7443d56) · 枫落1911 | 恒压与温控、WebUI、内核助手 | [GPL-2.0-only](LICENSE)，Copyright (C) 2025-2026 aapplle |

沿用 cvchg 上游对 [mingzun09/op13-cvchg](https://github.com/mingzun09/op13-cvchg) 的架构致谢。本次整合在 cvchg 中新增 PPS 启动与失败保护，调整安装、配置、WebUI 和打包流程；Rust 改动沿用 GPL-2.0-only。两个内核模块独立加载，各组件保留原有许可。
