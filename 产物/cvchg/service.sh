#!/system/bin/sh
if [ -d /data/adb/modules/cvchg ] || [ -d /data/adb/modules_update/cvchg ]; then
    echo "VoltFlow: conflicting cvchg installation" >&2
    exit 1
fi
# Boot daemon wrapper -> Rust static binary `bin/cvchg service`
case "$0" in
    */*) _sdir=${0%/*} ;;
    *)   _sdir=. ;;
esac
MODDIR=$(cd "$_sdir" 2>/dev/null && pwd)
[ -n "$MODDIR" ] || MODDIR=/data/adb/modules/voltflow_pjx110
MODDIR=${MODDIR%/}
[ -n "$MODDIR" ] || MODDIR=/
export PATH="/system/bin:/vendor/bin:/data/adb/ksu/bin:/data/adb/magisk:$PATH"
export MODDIR
export LOG_DIR="$MODDIR/logs"
export CONF="$MODDIR/cvchg.conf"
exec "$MODDIR/bin/cvchg" service
