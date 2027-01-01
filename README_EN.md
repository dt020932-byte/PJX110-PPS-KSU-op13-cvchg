# VoltFlow · PJX110 PPS 55 W and Constant-Voltage Charging Control

[简体中文](README.md) | [English](README_EN.md)

**OnePlus Ace 3 Pro** · KernelSU · ARM64 · **Beta.2** · `v1.0.0-beta.2`

[Download Beta.2](https://github.com/dt020932-byte/PJX110-PPS-KSU-op13-cvchg/releases/tag/v1.0.0-beta.2) · [Beta.2 changes](CHANGELOG.md#beta2--162) · [Version history](CHANGELOG.md) · [Installation and recovery](产物/cvchg/PJX110.md) · [Build from source](BUILD-PJX110.md) · [Licenses](#upstream-and-licenses)

VoltFlow combines the PPS runtime from PJX110-PPS-KSU with constant-voltage charging, thermal management, and monitoring from op13-cvchg in one KernelSU module. At startup, it checks the charging driver and required kernel files. When USB is disconnected, it enables the 55 W PPS profile in memory, verifies the result, and then starts cvchg. No separate PPS module is required. The factory DTBO is retained.

> [!WARNING]
> This is an independently maintained community project and is not certified by OnePlus. Device testing has been limited to the OnePlus Ace 3 Pro (PJX110). Beta.2 changes how PPS ramps up when initial current is low. The cause of charging interruptions is still unknown. Keep the module disabled until stock charging works again. Kernel changes, case-temperature injection, and temperature-zone adjustments can cause abnormal heat, reboots, or hardware damage. Back up your configuration and make sure KernelSU safe mode is available. Supervise every test. If anything behaves abnormally, disconnect the charger, disable the module, and reboot fully.

Beta.2 has one charging switch, Turbo, enabled by default on fresh installs and upgrades. Protocol priority is PPS, UFCS, then SVOOC. Upgrades reset settings and preserve logs. The continuous-charging and high-charge changes still need device validation. The cause of PPS interruptions near 60% remains unknown.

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
| `VoltFlow-PJX110-v1.0.0-beta.2.zip` | **Install this ZIP in KernelSU.** |
| `Beta.2-SHA256SUMS.txt` | Verify the module and matching source archive. |
| `VoltFlow-PJX110-v1.0.0-beta.2-source.zip` | Source, licenses, and two `.ko` files for rebuilding. |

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

## Turbo and high state of charge

Beta.2 restores thermal headroom clipped by a negotiated dip of at most 15 seconds only when temperature, samples and voltage headroom permit. Current still ramps through the closed loop. At 75–89%, steady voltage and closely tracking current can suppress repeated small load-induced cuts. The hold exits at 4435 mV, on a faster voltage rise, stale samples, CV-only entry or an active protection limit. Voltage and temperature ceilings are unchanged.

Disconnect USB to switch Turbo on the overview page, then reconnect. Fresh installs and upgrades enable it by default. Switching it off keeps PPS55 active and restores regular ramp timing and the general 85% threshold. To remove the in-memory kernel changes, disable the module in KernelSU and reboot unplugged. Logs, diagnostics and session history remain available for export.

- Turbo sets PPS_FAST_RAMP to 1, PPS_HOLD_W to 55 and PPS_SOC_CV_ONLY to 90. Switching off resets all three to zero. The switch preserves manual current limits. If the installer sees the stock 3000 mA limit before activation, it writes the 5000 mA PPS55 ceiling. Startup still requires verified 5000 mA readback. Negotiated limits and protection apply.
- At 10–59%, tightly tracking current can shorten the ramp wait to 0.5 seconds. Crossing 60% resumes regular timing without requesting a current cut. At 75–89%, the controller can shorten the wait from about two seconds to one for small steps with steady voltage, adequate headroom, fresh current tracking and a battery temperature from 22°C to below 38°C. High resistance, stale samples and active limits prevent early raises. Voltage protection may start before the 90% threshold.
- The PJX110 PPS control target stays at or below 4440 mV per cell. Turbo retains the 4400/4430 mV default warning and taper thresholds, predictive braking and high-voltage protection. The kernel uses profile 55 with boost 0 and the stock third-party curve. Existing cvchg temperature-zone adjustments and case-temperature injection remain active.
- The overview shows net battery-pack power. At 9 V and 5 A, bus power is capped at 45 W before system load and conversion losses. Sustained 55 W at high charge is not guaranteed. Check PPS_FAST_RAMP, PPS_HOLD, CV_ONLY, PPS_INTERRUPTED and BUS_DROP in diagnostics.

## Troubleshooting and recovery

- `PPS55 blocked`: preflight failed. Check the reason on the same line, the driver, factory DTBO, and conflicting modules.
- `PPS55 failed` or `.pps_pending` appears: stop testing, disconnect USB, disable the module, and reboot fully. Keep the failure marker to prevent repeated loading. Do not force-unload a running kernel module.
- **Abnormal heat, repeated disconnects, or rebooting**: disconnect immediately, disable or uninstall the module in KernelSU, and reboot fully. Use KernelSU safe mode if the device cannot boot normally. Turning off Turbo does not undo a kernel change made during the current boot.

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
