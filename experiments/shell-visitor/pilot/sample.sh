#!/bin/sh
# Only for the optional observer. Never wrap a guard in this script.
[ -n "${ARIKI_PILOT:-}" ] || exit 0

check_worker() {
    case "$0" in
        /*) worker="${0%/*}/pilot_worker" ;;
        *) exit 0 ;;
    esac
    [ -f "$worker" ] || exit 0
    [ ! -L "$worker" ] || exit 0
    [ -x "$worker" ] || exit 0
}

limit_resources() {
    ulimit -c 0 || exit 0
    case "$(/usr/bin/uname -s)" in
        Linux) ulimit -v 65536 || exit 0 ;;
        Darwin) ;;
        *) exit 0 ;;
    esac
}

check_worker
limit_resources
"$worker" sample >/dev/null 2>&1
exit 0
