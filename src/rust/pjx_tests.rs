// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const TABLE: &str = include_str!("../../产物/cvchg/pps/zeroflash_profiles.tsv");

#[test]
fn pjx_profiles_are_exact() {
    let mut n = 0;
    for row in TABLE
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
    {
        let fields: Vec<_> = row.split('|').collect();
        let a = offsets(TABLE, fields[0]).unwrap();
        assert_eq!(a.len(), 12);
        for (arg, value) in a.iter().zip(&fields[5..]) {
            assert_eq!(arg.split_once('=').unwrap().1, *value);
        }
        n += 1;
    }
    assert_eq!(n, 21);
    assert!(offsets(TABLE, &"0".repeat(64)).is_err());
    assert!(offsets("bad|row", "bad").is_err());
    assert!(compatible("6.1.118-android14-11-g123"));
    assert!(!compatible("6.1.118-android14-110-g123"));
    assert!(!compatible("6.1.118-android14-11-g123-16k"));
    assert!(!compatible("6.6.118-android15-8"));
}

#[test]
fn pjx_boot_requires_verified_readback() {
    let (root, env) = crate::tests::make_temp_env("pjx");
    let runtime = Runtime {
        env: &env,
        root: &root,
    };
    let params = root.join("sys/module/pjx110_pps_runtime/parameters");
    let boot = root.join("proc/sys/kernel/random/boot_id");
    fs::create_dir_all(boot.parent().unwrap()).unwrap();
    fs::write(&boot, "boot-a").unwrap();
    assert!(runtime.ready().is_err());
    assert!(!runtime.unplugged());
    fs::write(&env.usb_online_file, "0").unwrap();
    assert!(runtime.unplugged());
    runtime.arm().unwrap();
    assert!(runtime.arm().is_err());
    fs::create_dir_all(&params).unwrap();
    for (key, val) in [
        ("status", "-12"),
        ("profile", "55"),
        ("active_profile", "55"),
        ("active_boost", "0"),
        ("boost", "0"),
        ("pps_first", "1"),
        ("vc_max_curr_after", "5000"),
    ] {
        fs::write(params.join(key), val).unwrap();
    }
    assert!(runtime.finish().is_err());
    fs::write(params.join("status"), "2").unwrap();
    fs::write(
        env.vot_dir.join("PPS_CURR/status"),
        "PPS_CURR: MAX_VOTER: en=1, v=3000\n",
    )
    .unwrap();
    assert!(runtime.finish().is_err());
    fs::write(
        env.vot_dir.join("PPS_CURR/status"),
        "PPS_CURR: MAX_VOTER: en=1, v=5000\n",
    )
    .unwrap();
    assert!(runtime.ready().is_err());
    runtime.finish().unwrap();
    runtime.ready().unwrap();
    fs::write(params.join("active_profile"), "33").unwrap();
    assert!(runtime.ready().is_err());
    fs::write(params.join("active_profile"), "55").unwrap();
    fs::write(boot, "boot-b").unwrap();
    assert!(runtime.ready().is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn pjx_staged_install_checks_active_record_without_inheriting_it() {
    let (root, mut env) = crate::tests::make_temp_env("pjx-staged");
    let active = root.join("data/adb/modules/voltflow_pjx110");
    env.mod_dir = root.join("data/adb/modules_update/voltflow_pjx110");
    fs::create_dir_all(&env.mod_dir).unwrap();
    fs::create_dir_all(&active).unwrap();
    let runtime = Runtime {
        env: &env,
        root: &root,
    };
    let boot = root.join("proc/sys/kernel/random/boot_id");
    fs::create_dir_all(boot.parent().unwrap()).unwrap();
    fs::write(&boot, "boot-a").unwrap();
    let params = runtime.params();
    fs::create_dir_all(&params).unwrap();
    for (key, value) in [
        ("status", "2"),
        ("profile", "55"),
        ("active_profile", "55"),
        ("active_boost", "0"),
        ("boost", "0"),
        ("pps_first", "1"),
        ("vc_max_curr_after", "5000"),
    ] {
        fs::write(params.join(key), value).unwrap();
    }
    fs::write(
        env.vot_dir.join("PPS_CURR/status"),
        "PPS_CURR: MAX_VOTER: en=1, v=5000\n",
    )
    .unwrap();
    let active_dir = runtime.install_active_dir();
    assert_eq!(active_dir, active);
    assert!(runtime.ready_in(&active_dir).is_err());
    fs::write(active.join(".pps_boot"), "boot-a").unwrap();
    assert!(runtime.ready_in(&active_dir).is_ok());
    assert!(runtime.ready().is_err());
    assert!(!runtime.stamp().exists());
    fs::write(active.join(".pps_pending"), "boot-a").unwrap();
    assert!(runtime.ready_in(&active_dir).is_err());
    fs::remove_dir_all(root).unwrap();
}
