#!/system/bin/sh
if [ -d /data/adb/modules/cvchg ] || [ -d /data/adb/modules_update/cvchg ]; then
    abort "! 请先备份并卸载旧 cvchg，拔线重启后再安装 VoltFlow"
fi
SKIPUNZIP=0
_ver=$(awk -F= '$1=="version"{print $2; exit}' "$MODPATH/module.prop" 2>/dev/null | tr -d '\r ')
[ -n "$_ver" ] || _ver="cvchg"
_model=$(getprop ro.product.model 2>/dev/null | tr -d '\r')
_krel=$(cat /proc/sys/kernel/osrelease 2>/dev/null | tr -d '\r')
ui_print "- VoltFlow ${_ver} PJX110 integrated test build"
[ -n "$_model" ] && ui_print "- 当前设备: ${_model} | 内核: ${_krel:-unknown}"
ui_print "- 请拔线重启。动态启用 PPS 55W 档并验证成功后才启动恒压控制。"

set_perm_recursive "$MODPATH/bin" 0 0 0755 0755
set_perm_recursive "$MODPATH/pps" 0 0 0755 0644
[ -x "$MODPATH/bin/cvchg" ] || abort "! 缺少 cvchg 主程序"
if ! _pps_msg=$(MODDIR="$MODPATH" "$MODPATH/bin/cvchg" check-pps 2>&1); then
    ui_print "! ${_pps_msg}"
    abort "! PPS 预检未通过。请先恢复原厂 DTBO、卸载独立 PPS 模块并重启，核对内核和驱动版本。"
fi
ui_print "- $_pps_msg"

# 非欧加 oplus_chg_v2 平台刷入期硬拦截（避免误刷至华为/小米/vivo 等不兼容机型）
if [ -x "$MODPATH/bin/cvchg" ]; then
    if ! _plat_msg=$(MODDIR="$MODPATH" "$MODPATH/bin/cvchg" check-platform 2>&1); then
        ui_print "! 错误: 当前设备不支持恒压充电模块 (cvchg)"
        ui_print "! 原因: ${_plat_msg:-未检测到 oplus_chg_v2 充电投票框架}"
        ui_print "! 说明: 仅支持搭载 oplus_chg_v2 驱动的 OPPO / 一加 / 真我 (realme) 机型"
        abort "! 已中止安装：不兼容的充电平台"
    fi
    [ -n "$_plat_msg" ] && ui_print "- 平台校验通过: ${_plat_msg}"
elif [ ! -d /proc/oplus-votable ]; then
    ui_print "! 错误: 未检测到 /proc/oplus-votable，仅支持 OPPO / 一加 / 真我 (oplus_chg_v2) 机型"
    abort "! 已中止安装：不兼容的充电平台"
fi

_modpath_norm=${MODPATH%/}
if [ -n "$_modpath_norm" ] && [ "$_modpath_norm" != "/data/adb/modules/voltflow_pjx110" ]; then
    if [ -d /data/adb/modules/voltflow_pjx110/logs ]; then
        ui_print "- 保留历史日志与充电记录: logs/"
        mkdir -p "$MODPATH/logs"
        cp -af /data/adb/modules/voltflow_pjx110/logs/. "$MODPATH/logs/" 2>/dev/null
        # 清理瞬态锁、缓存与运行期状态文件（含 insmod 崩溃守卫，升级后允许重新尝试加载新 ko）
        rm -rf "$MODPATH/logs/.cvchg.lock" \
               "$MODPATH/logs/.service.lock" \
               "$MODPATH/logs/.conf.lock" \
               "$MODPATH/logs"/.*.lock.stale.* 2>/dev/null
        rm -f "$MODPATH/logs/.ht_hold" \
              "$MODPATH/logs/.thermal" \
              "$MODPATH/logs/.state" \
              "$MODPATH/logs/.shell_inject" \
              "$MODPATH/logs/.wait.pid" \
              "$MODPATH/logs/.shell_back_tz" \
              "$MODPATH/logs/.device_model" \
              "$MODPATH/logs/.soc_vendor" \
              "$MODPATH/logs/.batt_num" \
              "$MODPATH/logs/.voocphy_support" \
              "$MODPATH/logs/.ko_insmod_pending" \
              "$MODPATH/logs"/.*.tmp.* 2>/dev/null
    fi
fi

[ -f "$MODPATH/bin/cvchg.ko" ] && set_perm "$MODPATH/bin/cvchg.ko" 0 0 0644
if [ -d "$MODPATH/bin/ko" ]; then
    set_perm_recursive "$MODPATH/bin/ko" 0 0 0755 0644
fi
# Always use this version's device-calibrated defaults, including staged upgrades.
ui_print "- 按本版本默认值重新生成设备配置，不沿用旧配置"
if ! _init_msg=$(MODDIR="$MODPATH" "$MODPATH/bin/cvchg" init-conf 2>&1); then
    ui_print "! $_init_msg"
    abort "! 无法生成本版本配置，已中止安装"
fi
ui_print "- $_init_msg"
if ! _chk_out=$(MODDIR="$MODPATH" "$MODPATH/bin/cvchg" check-conf 2>&1); then
    ui_print "! $_chk_out"
    abort "! 新配置未通过安全校验，已中止安装"
fi
ui_print "- 配置安全校验通过: $_chk_out"
[ -d "$MODPATH/webroot" ] && set_perm_recursive "$MODPATH/webroot" 0 0 0755 0644
set_perm "$MODPATH/service.sh" 0 0 0755
set_perm "$MODPATH/post-fs-data.sh" 0 0 0755
[ -f "$MODPATH/uninstall.sh" ] && set_perm "$MODPATH/uninstall.sh" 0 0 0755
[ -f "$MODPATH/cvchg.conf" ] && set_perm "$MODPATH/cvchg.conf" 0 0 0644
