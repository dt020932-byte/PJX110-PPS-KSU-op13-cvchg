#!/system/bin/sh
# Backward-compatible WebUI CLI shim -> Rust static binary `bin/cvchg webui`
case "$0" in
    */*) _wdir=${0%/*} ;;
    *)   _wdir=. ;;
esac
MODDIR=$(cd "$_wdir/.." 2>/dev/null && pwd)
if [ -z "$MODDIR" ] || [ ! -f "$MODDIR/module.prop" ]; then
    [ -f /data/adb/modules/voltflow_pjx110/module.prop ] && MODDIR=/data/adb/modules/voltflow_pjx110
fi
[ -n "$MODDIR" ] || MODDIR=/data/adb/modules/voltflow_pjx110
export MODDIR
exec "$MODDIR/bin/cvchg" webui "$@"
