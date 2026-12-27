// SPDX-License-Identifier: GPL-2.0-only
// PJX110 integration, 2026-12-25. Kernel interface: qimaoaa's pjx110_pps_runtime.
use crate::sys::{find_cmd, read_pps_hw_max_ma, read_trimmed, write_atomic, SysEnv};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const PPS_MAX_MA: i64 = 5000;

const KO_SHA: &str = "0748358f2becd16230138cc12cf8a9591ee7359d55eb2d2d473dd4a4669aa775";
const TABLE_SHA: &str = "7b04bf659ffe910a3d0ce5861fef40c3a17e162902d84f53614acfa4c33823de";
const KEYS: [&str; 12] = [
    "cpa_curr_off",
    "cpa_dis_off",
    "cpa_def_off",
    "cpa_rdy_off",
    "cpa_sup_off",
    "cpa_xdef_off",
    "cpa_prio_off",
    "cpa_stride",
    "cpa_lock_off",
    "vc_lock_off",
    "pps_ostrat_off",
    "pps_fo_off",
];

fn compatible(release: &str) -> bool {
    release
        .strip_prefix("6.1.")
        .and_then(|s| s.split_once("-android14-11"))
        .is_some_and(|(patch, _)| {
            patch.parse::<u32>().is_ok()
                && crate::device::parse_kmi_key(release).as_deref() == Some("6.1-android14-11-4k")
        })
}

fn offsets(table: &str, sha: &str) -> Result<Vec<String>, String> {
    let row = table
        .lines()
        .find(|line| line.split('|').next() == Some(sha))
        .ok_or_else(|| format!("unsupported oplus_chg_v2.ko sha256={sha}"))?;
    let fields: Vec<_> = row.split('|').collect();
    if fields.len() != 17 || !fields[2].starts_with("PJX110_") {
        return Err("invalid table row".into());
    }
    KEYS.iter()
        .zip(&fields[5..])
        .map(|(k, v)| {
            v.parse::<u32>()
                .map(|n| format!("{k}={n}"))
                .map_err(|_| format!("invalid {k}"))
        })
        .collect()
}

fn output(cmd: &mut Command) -> Result<String, String> {
    let out = cmd.output().map_err(|e| format!("{cmd:?}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{:?}: {} {}",
            cmd.get_program(),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn hash(path: &Path) -> Result<String, String> {
    if !path.is_file() || path.is_symlink() {
        return Err(format!("missing or linked: {}", path.display()));
    }
    let result = output(Command::new(find_cmd("sha256sum")).arg(path))?;
    Ok(result
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string())
}

fn prop(key: &str) -> String {
    output(Command::new(find_cmd("getprop")).arg(key)).unwrap_or_default()
}

pub struct Runtime<'a> {
    env: &'a SysEnv,
    root: &'a Path,
}

impl<'a> Runtime<'a> {
    pub fn new(env: &'a SysEnv) -> Self {
        Self {
            env,
            root: Path::new("/"),
        }
    }

    fn params(&self) -> PathBuf {
        self.root.join("sys/module/pjx110_pps_runtime/parameters")
    }
    fn pending(&self) -> PathBuf {
        self.env.mod_dir.join(".pps_pending")
    }
    fn stamp(&self) -> PathBuf {
        self.env.mod_dir.join(".pps_boot")
    }
    fn boot_id(&self) -> Result<String, String> {
        read_trimmed(&self.root.join("proc/sys/kernel/random/boot_id"))
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "boot_id unavailable".into())
    }
    fn ko(&self) -> PathBuf {
        self.env.mod_dir.join("pps/pjx110_pps_runtime.ko")
    }

    pub fn enabled(&self) -> bool {
        self.enabled_in(&self.env.mod_dir)
    }

    fn enabled_in(&self, mod_dir: &Path) -> bool {
        !self.env.dry_run
            && !mod_dir.join("disable").exists()
            && !mod_dir.join("remove").exists()
    }

    pub fn preflight(&self) -> Result<Vec<String>, String> {
        self.preflight_with_active_dir(&self.env.mod_dir)
    }

    pub fn install_preflight(&self) -> Result<Vec<String>, String> {
        self.preflight_with_active_dir(&self.install_active_dir())
    }

    fn install_active_dir(&self) -> PathBuf {
        // KernelSU stages the new payload separately from the running module.
        // Only installer preflight may use the active module's boot record.
        if self.env.mod_dir == self.root.join("data/adb/modules_update/voltflow_pjx110") {
            self.root.join("data/adb/modules/voltflow_pjx110")
        } else {
            self.env.mod_dir.clone()
        }
    }

    fn preflight_with_active_dir(&self, active_dir: &Path) -> Result<Vec<String>, String> {
        let device = [
            "ro.product.model",
            "ro.product.device",
            "ro.product.vendor.device",
            "ro.product.odm.device",
            "ro.build.product",
        ]
        .iter()
        .any(|key| {
            matches!(
                prop(key).to_ascii_lowercase().as_str(),
                "pjx110" | "corvette"
            )
        });
        if !device || !compatible(&read_trimmed(&self.env.osrelease_file).unwrap_or_default()) {
            return Err("requires PJX110 / 6.1.*-android14-11 (4K)".into());
        }
        let other = self.root.join("data/adb/modules/PJX110_PPS_KSU");
        if (other.exists() && !other.join("disable").exists())
            || self
                .root
                .join("data/adb/modules_update/PJX110_PPS_KSU")
                .exists()
        {
            return Err("remove separate PJX110_PPS_KSU and reboot".into());
        }
        if self.pending().exists() {
            return Err("previous activation incomplete (.pps_pending); blocked".into());
        }
        if self.params().exists() {
            if !self.enabled() {
                return Err("no verified PPS activation for this boot".into());
            }
            self.ready_in(active_dir)?;
        } else {
            let soc = self.env.dt_root.join("soc");
            if !soc.is_dir()
                || !matches!(soc.join("oplus,pps_charge").try_exists(), Ok(false))
                || self.env.vot_dir.join("PPS_CURR").exists()
            {
                return Err("DT unavailable or PPS already present; requires stock DTBO".into());
            }
        }
        let table = self.env.mod_dir.join("pps/zeroflash_profiles.tsv");
        if hash(&self.ko())? != KO_SHA || hash(&table)? != TABLE_SHA {
            return Err("PPS payload integrity failure".into());
        }
        let driver = ["vendor_dlkm", "vendor", "odm"]
            .iter()
            .map(|dir| self.root.join(dir).join("lib/modules/oplus_chg_v2.ko"))
            .find(|p| p.is_file() && !p.is_symlink())
            .ok_or("oplus_chg_v2.ko missing")?;
        offsets(
            &fs::read_to_string(table).map_err(|e| e.to_string())?,
            &hash(&driver)?,
        )
    }

    pub fn unplugged(&self) -> bool {
        read_trimmed(&self.env.usb_online_file).as_deref() == Some("0")
    }

    fn verify(&self) -> Result<(), String> {
        let dir = self.params();
        for (k, want) in [
            ("status", "2"),
            ("profile", "55"),
            ("active_profile", "55"),
            ("boost", "0"),
            ("active_boost", "0"),
            ("pps_first", "1"),
            ("vc_max_curr_after", "5000"),
        ] {
            let got = read_trimmed(&dir.join(k)).unwrap_or_default();
            if got != want {
                return Err(format!(
                    "{k}={got} expected {want}, failure_code={:?}",
                    read_trimmed(&dir.join("failure_code"))
                ));
            }
        }
        if read_pps_hw_max_ma(self.env) != PPS_MAX_MA
            || !self.env.vot_dir.join("PPS_DISABLE/status").is_file()
        {
            return Err("PPS votables missing or MAX_VOTER != 5000".into());
        }
        Ok(())
    }

    pub fn ready(&self) -> Result<(), String> {
        self.ready_in(&self.env.mod_dir)
    }

    fn ready_in(&self, mod_dir: &Path) -> Result<(), String> {
        if !self.enabled_in(mod_dir)
            || mod_dir.join(".pps_pending").exists()
            || read_trimmed(&mod_dir.join(".pps_boot")) != Some(self.boot_id()?)
        {
            return Err("no verified PPS activation for this boot".into());
        }
        self.verify()
    }

    fn arm(&self) -> Result<(), String> {
        let boot = self.boot_id()?;
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(self.pending())
            .map_err(|e| format!("PPS guard: {e}"))?;
        f.write_all(boot.as_bytes())
            .and_then(|_| f.sync_all())
            .and_then(|_| File::open(&self.env.mod_dir)?.sync_all())
            .map_err(|e| format!("PPS guard sync: {e}"))
    }

    fn finish(&self) -> Result<(), String> {
        self.verify()?;
        write_atomic(&self.stamp(), &self.boot_id()?, 0o600, true)
            .and_then(|_| fs::remove_file(self.pending()))
            .map_err(|e| e.to_string())
    }

    pub fn activate(&self, args: &[String]) -> Result<(), String> {
        if !self.enabled()
            || prop("sys.boot_completed") != "1"
            || File::open(self.env.vot_dir.join("UFCS_DISABLE/status")).is_err()
        {
            return Err("boot or charging driver not ready".into());
        }
        if self.params().exists() {
            return self.ready();
        }
        self.arm()?;
        if !self.unplugged() || !self.enabled() {
            let _ = fs::remove_file(self.pending());
            return Err("activation cancelled; unplug USB".into());
        }
        // The upstream module pins itself: even a successful insmod may leave a partial activation.
        output(
            Command::new(find_cmd("insmod"))
                .arg(self.ko())
                .args(["activate=1", "profile=55", "pps_first=1", "boost=0"])
                .args(args),
        )?;
        std::thread::sleep(std::time::Duration::from_secs(2));
        self.finish()
    }
}

#[cfg(test)]
#[path = "pjx_tests.rs"]
mod tests;
