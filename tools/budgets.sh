#!/bin/sh
# SPDX-FileCopyrightText: 2026 Mohamed Hammad <Mohamed.Hammad@SpacecraftSoftware.org>
# SPDX-License-Identifier: GPL-3.0-or-later
#
# The §22 budget gate (R-306): measures each AGENTS.md "Budgets" row against
# its ceiling and fails when one is exceeded. Run inside `nix develop` (it
# needs hyperfine, jaq, GNU time and mpv). Prints one TSV line per row:
#   resource  measured  ceiling  margin%  verdict
#
#   sh tools/budgets.sh

set -eu

# Ceilings, as declared in AGENTS.md "Budgets". Change them only together.
JOIN_P95_MS=10
LAUNCH_MAX_MS=500
BINARY_MAX_BYTES=2097152
RSS_MAX_KIB=8192

root=$(git rev-parse --show-toplevel)
cd "$root"
cargo build --release --locked --quiet
bin="$root/target/release/rendezvous"

work=$(mktemp -d)
# shellcheck disable=SC2329 # invoked by the EXIT trap below
cleanup() {
    # Only the players this run started: their command line names $work.
    pkill -f -- "--input-ipc-server=$work/.umpv" 2>/dev/null || true
    rm -rf "$work"
}
trap cleanup EXIT

# An inherited override would point every call at someone else's player.
unset RENDEZVOUS_SOCKET
export UMPV_SOCKET_DIR="$work"
export MPV="mpv --no-config --vo=null --ao=null --force-window=no"
i=1
while [ "$i" -le 10 ]; do
    : > "$work/f$i.mkv"
    i=$((i + 1))
done
targets=$(i=1; while [ "$i" -le 10 ]; do printf '%s ' "$work/f$i.mkv"; i=$((i + 1)); done)

failed=0
row() {
    # resource measured ceiling (integers in the same unit)
    margin=$(( (100 * ($3 - $2)) / $3 ))
    verdict=ok
    if [ "$2" -gt "$3" ]; then
        verdict=EXCEEDED
        failed=1
    fi
    printf '%s\t%s\t%s\t%s%%\t%s\n' "$1" "$2" "$3" "$margin" "$verdict"
}

# One unmeasured warm-up launch: mpv's first start on a fresh host builds its
# fontconfig cache (about a second on a CI runner), a one-time cost that is
# not the launch path's steady state.
"$bin" queue add --json -- 'av://lavfi:sine=duration=1' > /dev/null
pkill -f -- "--input-ipc-server=$work/.umpv" 2>/dev/null || true

# Launch path: a fresh player each run, until playback starts.
launch_max=0
i=1
while [ "$i" -le 10 ]; do
    pkill -f -- "--input-ipc-server=$work/.umpv" 2>/dev/null || true
    rm -f "$work/.umpv"
    t0=$(date +%s%N)
    "$bin" queue add --json -- 'av://lavfi:sine=duration=120' > /dev/null
    t=$(( ($(date +%s%N) - t0) / 1000000 ))
    [ "$t" -gt "$launch_max" ] && launch_max=$t
    i=$((i + 1))
done

# Join path: 10 local files into the running player.
hyperfine -N --warmup 3 --runs 50 --export-json "$work/join.json" \
    "$bin queue add --json -- $targets" > /dev/null 2>&1
# hyperfine 2.x: one record per run under .measurements (1.x had .times).
join_p95_us=$(jaq -r '[.results[0].measurements[].time_wall_clock.value] | sort | .[(length * 0.95 | floor)] * 1000000 | floor' "$work/join.json")

# Peak RSS of the reference workload itself: queueing the 10 files. The
# command's own status is checked, so a failed run never yields a reading.
# shellcheck disable=SC2086 # $targets is a deliberate word list
command time -f '%M' -o "$work/rss" "$bin" queue add --json -- $targets > /dev/null \
    || { printf '[ERROR] the RSS workload failed\n' >&2; exit 1; }
rss=$(tail -n 1 "$work/rss")
size=$(wc -c < "$bin")

printf 'resource\tmeasured\tceiling\tmargin\tverdict\n'
row join_p95_us "$join_p95_us" $((JOIN_P95_MS * 1000))
row launch_max_ms "$launch_max" "$LAUNCH_MAX_MS"
row binary_bytes "$size" "$BINARY_MAX_BYTES"
row peak_rss_kib "$rss" "$RSS_MAX_KIB"
exit "$failed"
