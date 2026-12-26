#!/system/bin/sh
if [ -d /data/adb/modules/cvchg ] || [ -d /data/adb/modules_update/cvchg ]; then
    echo "VoltFlow: conflicting cvchg installation" >&2
    exit 1
fi
# Boot-early stale state cleanup -> Rust static binary `bin/cvchg post-fs-data`
case "$0" in
    */*) _pdir=${0%/*} ;;
    *)   _pdir=. ;;
esac
MODDIR=$(cd "$_pdir" 2>/dev/null && pwd)
[ -n "$MODDIR" ] || MODDIR=/data/adb/modules/voltflow_pjx110
export MODDIR
[ -x "$MODDIR/bin/cvchg" ] && exec "$MODDIR/bin/cvchg" post-fs-data
exit 0
