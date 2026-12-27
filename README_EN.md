# VoltFlow · PJX110 PPS 55 W and Constant-Voltage Charging Control

[简体中文](README.md) | [English](README_EN.md)

**OnePlus Ace 3 Pro** · KernelSU · ARM64 · **Alpan.9 test release** · `v1.0.0-alpha.9`

[Download Alpan.9](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-alpha.9) · [Alpan.9 changes](CHANGELOG.md#alpan9--159) · [Version history](CHANGELOG.md) · [Installation and recovery](产物/cvchg/PJX110.md) · [Build from source](BUILD-PJX110.md) · [Licenses](#upstream-and-licenses)

The source includes the [Alpan.10 fixes](CHANGELOG.md#alpan10--160). Upgrades now support an active PPS runtime from the installed version, and the author shown in KernelSU has been updated. The download link above is for the published Alpan.9 build.

VoltFlow combines the PPS runtime from PJX110-PPS-KSU with constant-voltage charging, thermal management, and monitoring from op13-cvchg in one KernelSU module. At startup, it checks the charging driver and required kernel files. When USB is disconnected, it enables the 55 W PPS profile in memory, verifies the result, and then starts cvchg. No separate PPS module is required. The factory DTBO is retained.

> [!WARNING]
> This is an independently maintained community project and is not certified by OnePlus. The integrated release has not been verified on a PJX110 device. Kernel changes, case-temperature injection, and temperature-zone adjustments can cause abnormal heat, reboots, or hardware damage. Back up your configuration and make sure KernelSU safe mode is available. Supervise every test. If anything behaves abnormally, disconnect the charger, disable the module, and reboot fully.

Since Alpan.9, fresh installs and upgrades leave the PPS performance preset off. With USB disconnected, the tuning page can enable or disable it. Protocol handshake priority is PPS, then UFCS, then SVOOC. Upgrades regenerate and validate device-calibrated defaults. Saved settings are discarded. The preset does not change other protocols, temperature settings, or voltage settings.

Alpan.7 added PPS bus voltage, kernel current-limit and same-value vote readings to the home screen, along with accumulated battery-side time at or above 42 W and 45 W. The kernel limit is not a measured current. Alpan.7 also added a separate PPS constant-voltage battery threshold. With steady-power control enabled, the controller filters a single bus-voltage dip and tightens the request immediately when voltage recovers or the current ceiling drops.

The home screen shows a two-minute battery-pack net-power graph, monitoring duration, time-weighted average, and sampled peak. Statistics reset when USB is disconnected, the protocol changes, or sampling is interrupted for more than 10 seconds. Current-limit explanations are inferred from the control phase and current ceiling. Detailed events are available in diagnostic logs.

## Compatibility checks

| Item | Requirement |
| --- | --- |
| Device | OnePlus Ace 3 Pro, model `PJX110`, codename `corvette`, rooted with KernelSU |
| Kernel | `6.1-android14-11-4k`, 4 KiB pages. The cvchg upstream lists this KMI as experimental. |
| Firmware | Keep the factory DTBO for the installed firmware. The charging driver SHA-256 must match the [compatibility table](产物/cvchg/pps/zeroflash_profiles.tsv). |
| Accessories | For the 55 W profile, use a PPS charger supporting 11 V / 5 A and a 5 A E-Marker cable. |

The compatibility table contains 21 entries for ColorOS 15, 16, and 17. The PPS upstream has only marked `PJX110_16.0.2.400` as device-tested. Driver builds can differ even on the same OS version. Follow the installation preflight result.

## Download and install

| File | Purpose |
| --- | --- |
| `VoltFlow-PJX110-v1.0.0-alpha.9.zip` | **Install this ZIP in KernelSU.** |
| `Alpha.9-SHA256SUMS.txt` | Verify the module and matching source archive. |
| `VoltFlow-PJX110-v1.0.0-alpha.9-source.zip` | Source, licenses, and two `.ko` files for rebuilding. |

1. Back up the existing `cvchg.conf`. If you previously used the PPS partition-flashing mode, restore the factory DTBO for the current firmware using the [PPS upstream instructions](https://github.com/qimaoww/PJX110-PPS-KSU).
2. Uninstall `PJX110_PPS_KSU`, disable other charging, thermal, or protocol-modifying modules, disconnect USB, and reboot.
3. Install the module ZIP above with KernelSU. An existing VoltFlow installation can be upgraded in place. The installer resets settings, keeps historical logs, and aborts if preflight, configuration generation, or safety validation fails.
4. Reboot again with USB disconnected. If the phone starts while connected, the service waits for disconnection. Check the log entries below before connecting a charger.

## Confirm operation

Find these entries from the current boot in `/data/adb/modules/voltflow_pjx110/logs/cvchg.log`, in this order:

```text
PPS55 ready: status=2 profile=55 boost=0 MAX_VOTER=5000
service start ...
```

`PPS55 ready` confirms that the kernel profile was enabled. After connecting a charger, the WebUI must show **PPS (type 8)** to confirm PPS negotiation between the phone and charger. A multi-protocol charger may choose UFCS or SuperVOOC instead.

Boost is disabled in this release. `PPS_CAP_MAX` defaults to 5000 mA and accepts 500–5000 mA. **55 W is the profile ceiling**, while actual power varies with battery level, temperature, charger, and cable.

## Settings and power readings

Disconnect USB before changing values under WebUI → Tuning, then save and reconnect. After upgrading, reapply any custom settings using this version’s tuning page.

| Setting | Default | Purpose |
| --- | --- | --- |
| `PPS_ENABLE` | 1 | Enable PPS control. Protocol selection also depends on the device and charger. |
| `PPS_CAP_MAX` | 5000 mA | PPS bus-current ceiling, range 500–5000 mA. |
| `PPS_HOLD_W` | 0 | Bus power request ceiling, off by default. Set 30–55 W to enable. |
| `PPS_FAST_RAMP` | 0 | Fast ramp is off by default. It shortens the ramp wait when feedback conditions are met. |
| `SOC_CV_ONLY` | 85% | General constant-voltage battery threshold. |
| `PPS_SOC_CV_ONLY` | 0 | Follows the general threshold. Set 1–90 for a PPS-specific threshold. |

The WebUI home screen reports battery-pack power. For example, 9 V at 5 A is 45 W at the bus, while system use and conversion losses make battery-side power lower. Use a USB power meter that supports the relevant PPS profile to verify input power. Steady-power control does not raise the negotiated voltage by itself.

## PPS steady-power control (test)

With USB disconnected, open WebUI → Tuning → **PPS steady power** below the PPS ceiling. Enter `40` to target about 40 W at the bus, `55` to use the available current budget, or `0` to disable it. Save, then reconnect. Steady-power control and fast ramp can be configured independently. Voltage, protocol, and thermal limits still constrain actual power, and current continues to taper during the constant-voltage phase. See the [usage guide](产物/cvchg/PJX110.md).

After a brief PPS downgrade, recovery can be faster. The effective cutoff is the lower of the PPS threshold and 90%. A fresh calibration defaults to 0, which follows the general threshold. Changing the PPS threshold does not change UFCS or SuperVOOC thresholds. Per-cell voltage, temperature, sampling, and kernel protections remain active.

A PJZ110 dual-cell substitute model was used, starting at 83.5% and dropping from 55 W to 33 W near 86% for two seconds. With steady power set to 55 W, the 8 mΩ case increased battery-side time at or above 42 W before the displayed 90% from 0 to 70 seconds when the PPS threshold changed from 85% to 90%. The single-cell peak over 200 seconds increased from 4399 to 4451 mV. The 12, 22, and 30 mΩ cases did not trigger fast recovery. At a 90% threshold, time at or above 42 W was 16, 18, and 19.2 seconds respectively. None of the four cases reached 45 W battery-side power. These simulations do not predict device behavior.

The next table compares steady power disabled and set to 55 W in the dual-cell substitute model. The simulated charger drops from the 55 W profile to 33 W at 60 seconds, then recovers. It reports accumulated bus-input time at or above 40 W between recovery and 180 seconds.

| Starting condition | Time at or above 40 W (off → on) |
| --- | --- |
| 30%, 8-second downgrade | 27 → 108 seconds |
| 78%, 22 mΩ, 4-second downgrade | 47 → 103 seconds |
| 78%, 30 mΩ, 4-second downgrade | Insufficient voltage headroom; curve unchanged |

In a 78% start with 22 mΩ and no downgrade, both settings produced the same power curve. At 85%, the single-cell voltage was 4420 mV and the current request remained 5000 mA. Current then tapered normally and charging ended.

## PPS fast ramp (test)

Fresh calibration leaves fast ramp off by default. To change it, disconnect USB, open WebUI → Tuning → Fast charging protocol, toggle **PPS fast ramp (test)**, and save. Reconnect and confirm that the active protocol is PPS. Between 10% and 59% battery, with battery temperature at least 22°C and below 38°C, the ramp wait may drop from about 2 seconds to about 1 second when voltage, thermal, and current feedback meet the required conditions. `PPS_FAST_RAMP soc=` in the log marks an early ramp request. Turn the option off and save to restore the usual timing. Existing cvchg temperature-zone adjustment and case-temperature injection remain active, so thermal behavior differs from stock.

In the dual-cell substitute model, time from takeover until estimated current reached 4 A improved from 5 to 3 seconds in the fastest case. Two other cases remained at 5 and 6 seconds. This simulation cannot predict total PJX110 charging time.

## Troubleshooting and recovery

- `PPS55 blocked`: preflight failed. Check the reason on the same line, the driver, factory DTBO, and conflicting modules.
- `PPS55 failed` or `.pps_pending` appears: stop testing, disconnect USB, disable the module, and reboot fully. Keep the failure marker to prevent repeated loading. Do not force-unload a running kernel module.
- **Abnormal heat, repeated disconnects, or rebooting**: disconnect immediately, disable or uninstall the module in KernelSU, and reboot fully. Use KernelSU safe mode if the device cannot boot normally. Turning off PPS in the WebUI does not undo a kernel change made during the current boot.

## Architecture

| Layer | Technology and implementation | Responsibility |
| --- | --- | --- |
| Install and startup | KernelSU, Android Shell, [installer](产物/cvchg/customize.sh) | Preflight, conflict checks, startup, and recovery |
| User-space service | Rust 2021, Cargo, AArch64 Linux musl | Read device state and manage protocols and hardware writes |
| Charging control | [Decision engine](src/rust/control/engine.rs), [PID](src/rust/control/pid.rs), [thermal control](src/rust/control/thermal.rs) | Calculate target current from samples, protocol limits, and protections |
| Kernel components | C, [cvchg](src/cvchg.c), [PPS runtime](third_party/PJX110-PPS-KSU/src/zeroflash) | Two separately loaded kernel modules for charging support and PPS profiles |
| WebUI | [HTML, CSS, JavaScript](产物/cvchg/webroot) | Monitoring, configuration, and diagnostics |
| Build and validation | Bash, Python, Clippy, [closed-loop simulation](src/rust/control/sim.rs), [log replay](src/rust/control/replay.rs) | Check versions, control behavior, and package structure |

## Source and build

[src/rust/pjx.rs](src/rust/pjx.rs) checks driver compatibility, files, dynamic loading, and status read-back. [service.rs](src/rust/service.rs) waits for USB disconnection and checks PPS status before starting cvchg. Installation preflight is in [customize.sh](产物/cvchg/customize.sh). Tests are in [pjx_tests.rs](src/rust/pjx_tests.rs).

Start with the [build guide](BUILD-PJX110.md). The Git repository and GitHub-generated source archives do not include the two `.ko` files. Use the matching source archive from the release to rebuild. Keep source, original author credits, and licenses when redistributing the module.

## Feedback and contributions

Open an [Issue](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/issues) with build number, OS version, kernel KMI, charger, cable, protocol, battery level, bus voltage, temperature, and reproduction steps. Say whether power readings came from the WebUI or a USB meter. Remove serial numbers, account details, device identifiers, and personal paths from logs before uploading.

For charging-control changes, include the corresponding simulation or replay case and its results. Do not commit device logs, local environment configuration, or build artifacts.

## Upstream and licenses

| Upstream and original author | Components used | License |
| --- | --- | --- |
| [qimaoww/PJX110-PPS-KSU · v1.3.0-rc8](https://github.com/qimaoww/PJX110-PPS-KSU/tree/8c0120fb2211fd71c2aceb754c25b68b73e7bf09) · qimaoaa | PPS runtime, compatibility table, and [source](third_party/PJX110-PPS-KSU/src/zeroflash) | [Upstream GPLv3](产物/cvchg/pps/LICENSE). `pjx110_pps_runtime.c` and `module_meta.c` are separately marked GPL-2.0-only. |
| [aapplle/op13-cvchg · v2.4.3](https://github.com/aapplle/op13-cvchg/tree/34627d24079d2e8466cb7b657e7aed72b7443d56) · 枫落1911 | Constant-voltage control, thermal management, WebUI, and kernel helper | [GPL-2.0-only](LICENSE), Copyright (C) 2025-2026 aapplle |

The project also follows the cvchg upstream architecture acknowledgement for [mingzun09/op13-cvchg](https://github.com/mingzun09/op13-cvchg). This integration adds PPS startup and failure protection to cvchg and adjusts installation, configuration, WebUI, and packaging. Rust changes remain GPL-2.0-only. The two kernel modules load independently and retain their original licenses.
