#!/usr/bin/env bash
# build.sh SHARD: bins/ORDER/COMMIT, the counter (kinds/patch.py) in each of the five commits, plain native builds as our matches
# play them, each in two orders of its functions. Every program has to walk the bench of its commit, or this stops.
set -euo pipefail
COMMITS="972afd20:968910 8f441ca6:1358417 353207ca:1268216 a2b6dc4e:1477224 4abe6138:1417921"
at=$PWD
if [[ ${1:-} == one ]]; then
  h=${2%%:*} want=${2##*:} seed=$3; cd "$at/work/$h"
  RUSTFLAGS="-C target-cpu=native -C link-arg=-fuse-ld=lld -C link-arg=-Wl,--shuffle-sections=.text*=$seed" cargo build --release --locked --target-dir "$at/work/t-$h-$seed" --bin MoruMori-1 > "$at/work/$h-$seed.log" 2>&1 || { tail -40 "$at/work/$h-$seed.log" >&2; exit 255; }
  mkdir -p "$at/bins/$seed"; cp "$at/work/t-$h-$seed/release/MoruMori-1" "$at/bins/$seed/$h"; rm -rf "$at/work/t-$h-$seed"
  said=$("$at/bins/$seed/$h" bench | tail -1); [[ ${said%% *} == "$want" ]] || { echo "$h, order $seed: $said, not $want" >&2; exit 255; }
  echo "$h, order $seed: $said"; exit
fi
shard=$1; rm -rf work bins; mkdir work bins
for c in $COMMITS; do h=${c%%:*}; git worktree add -q --detach "work/$h" "$h"; python3 kinds/patch.py "work/$h"; done
for seed in $((2 * shard + 1)) $((2 * shard + 2)); do for c in $COMMITS; do echo "$c $seed"; done; done | xargs -P "$(nproc)" -L 1 bash "$0" one
