# PJX110 整合版源码 · 2027-01-01

来源和各组件许可证见 [PJX110.md](产物/cvchg/PJX110.md)。本版编译 Rust 用户态，cvchg 内核助手使用上游二进制，PPS 运行时沿用 Alpan.10 从配套源码编译的二进制。源码压缩包附带这两个固定输入及对应源码，便于离线重新打包；不要将 `.ko` 提交进 cvchg 仓库。

## 复建安装包

建议使用同一次发布中的 `VoltFlow-PJX110-v1.0.0-beta.2-source.zip`，按 `Beta.2-SHA256SUMS.txt` 校验。若从 Git 仓库或 GitHub 自动生成的源码包开始，请按下方路径补齐两个 `.ko`。上游工作流归档于 `docs/upstream-build.yml`，不自动执行。

Linux，Bash、Rust 1.90.0、Clippy、binutils、Python 3 + pyelftools、mksh、Node.js、zip、sha256sum。在解压后的源码根目录运行：

```sh
rustup target add aarch64-unknown-linux-musl
rustup component add clippy
./src/build.sh --rust
ZIP_NAME=VoltFlow-PJX110-v1.0.0-beta.2.zip ./src/build.sh --pack-only
```

输出在 `产物/`。不要直接将源码 ZIP 刷入手机。内核输入：

- `产物/cvchg/bin/ko/6.1-android14-11-4k.ko`：上游 [v2.4.3](https://github.com/aapplle/op13-cvchg/releases/tag/v2.4.3) 的 `cvchg-universal-v2.4.3.zip` 内同路径 `bin/ko/`。文件 SHA-256 `54d6d16324d1f2c5c09da7f76392432f73b61a881e778a179c3268e12867d147`。源码 `src/cvchg.c`；另行编译所需 AOSP android14-6.1-lts、内核配置、工具链、符号表及步骤见 [上游工作流](docs/upstream-build.yml) 的 6.1-android14-11-4k 条目和 `abi/`。工作流是上游通用版参考，本整合版使用上面的本地打包命令。
- `产物/cvchg/pps/pjx110_pps_runtime.ko` 沿用 Alpan.10 构建，启用 PPS 优先时按 PPS、UFCS、SVOOC 排序。`zeroflash_profiles.tsv` 保留上游适配表。`src/build.sh` 和 `src/rust/pjx.rs` 校验两份文件的 SHA-256。对应 C 源码、输入 DTB、生成脚本在 `third_party/PJX110-PPS-KSU/src/zeroflash/`。用支持 AArch64、KCFI 的 Clang 和 ld.lld，运行其中的 `python3 build.py` 可独立构建；工具链差异可能改变哈希，未验证的替换文件会被拒绝。

## 修改记录

2026-12-25，pjx.1 在上游 cvchg v2.4.3 基础上：`src/rust/pjx.rs` 新增 PPS 动态加载，`main.rs`、`service.rs` 管理启动和写入顺序；`config.rs`、模块配置和 WebUI 限制 PPS 上限；`pjx_tests.rs`、`tests.rs` 覆盖匹配和状态验证。`control/replay.rs` 和 `tests.rs` 各有一处等价的 Clippy 清理。更新了安装脚本、打包脚本、版本与说明。

2026-12-25，在 `control/engine.rs`、`control/pid.rs` 和 `control/proto.rs` 中增加按反馈提前升流的逻辑，更新了配置、WebUI、日志与测试。`cargo test sim_pps_fast_ramp_waits_for_feedback -- --nocapture` 可重跑三组模拟。

2026-12-26，在 `control/proto.rs` 按 VBUS 计算请求电流上限，`control/engine.rs` 处理短时协商降档引起的温控积分限幅。同步更新配置、WebUI、日志与测试。`cargo test pps_hold -- --nocapture` 可重跑稳功率、短时降档、高电量、温控退出及完整充电模拟。内核文件不变。

Alpan.5 将 PPS 快速恢复窗口的电量上限从 85% 调至 90%，默认配置保持 85%。使用 `cargo test sim_pps_hold_to_90 -- --nocapture` 对比 85% 和 90% 门限。此测试按电池采样计算功率，使用 PJZ110 双串替代模型，不能代替 PJX110 实测。

2026-12-31，极速本地测试版保留内部版本号，更新首次安装的 PPS55 上限、极速开关和高电量反馈升流。使用 cargo test pjx_ -- --nocapture 复验，实际功率以设备为准。

2027-01-01，Beta.2 发布连续充电优化，调整 PJX110 极速模式的短时降档恢复余量，抑制平稳电压下的小负载重复收流。`cargo test pjx_pps_long_session -- --nocapture` 包含从 20% 起充、四组内阻、短时降档及保护退出场景；`cargo test pjx_pps_steady_taper -- --nocapture` 检查保持和制动边界。仿真使用通用双串模型，不能将模拟耗时当作真机充电时间。
