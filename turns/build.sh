#!/usr/bin/env bash
# build.sh SHARD LAYOUTS NODES JOBS: plain/FORM.KIND.SEED, each form built as our release is: its flags, and a profile of its own.
#   forms   off1 off2 off3      65e0d3b8 (v0.3.4), with three profiles
#           back1 back2 back3   c168b7b8 on top of it, with the same three pairs of depths
#   kinds   v3, and v4 where the processor has it, with the flags of scripts/ccrl.py; arm on ARM
# The release's profile is that of `bench 13` and `bench 15`. A profile moves such gains by more than their margins, so a form has
# three, of three pairs of depths that change from runner to runner, and each is linked in LAYOUTS orders of its functions.
# Every program has to walk a bench of NODES nodes, or this stops.
set -euo pipefail
OFF=65e0d3b887f5dc317008dc3391fffc88ff3f8c57 BACK=c168b7b8d464aece60bda86286f345c04b99b16d
PAIRS=("13 15" "12 15" "13 16" "12 14" "13 14" "14 15")
ARM_FLAGS='-C target-cpu=generic' V3='-C target-cpu=x86-64-v3'
V4='-C target-cpu=x86-64-v4 -C target-feature=+avx512vnni,+avx512vbmi,+avx512vbmi2,+avx512bitalg'

flags() { case $1 in v3) echo "$V3" ;; v4) echo "$V4" ;; arm) echo "$ARM_FLAGS" ;; esac; }
pair() { echo "${PAIRS[($1 + $2 - 1) % ${#PAIRS[@]}]}"; } # of runner $1, profile $2
work=$PWD/work

if [[ ${1:-} == record ]]; then # the program that counts, and what it counts
  tree=$2 kind=$3 shard=$4 nodes=$5; cd "$work/$tree"
  RUSTFLAGS="$(flags "$kind") -C profile-generate=$work/unused" cargo build --release --locked --target-dir "gen-$kind" --bin MoruMori-1 > "gen-$kind.log" 2>&1 || { tail -40 "gen-$kind.log" >&2; exit 255; }
  for p in 1 2 3; do
    raw=$work/raw-$tree$p-$kind; mkdir -p "$raw"
    for depth in $(pair "$shard" "$p"); do
      said=$(LLVM_PROFILE_FILE="$raw/$depth-%m.profraw" "gen-$kind/release/MoruMori-1" bench "$depth" | tail -1)
      [[ $depth != 13 || ${said%% *} == "$nodes" ]] || { echo "$tree, $kind, counting: $said, not $nodes" >&2; exit 255; }
    done
    "$PROFDATA" merge -o "$work/$tree$p-$kind.profdata" "$raw"
  done
  exit
fi

if [[ ${1:-} == use ]]; then # built with its counts, then linked again and again
  tree=$2 p=$3 kind=$4 shard=$5 nodes=$6 layouts=$7; form=$tree$p; temps=$work/temps-$form-$kind; mkdir -p "$temps"; at=$PWD; cd "$work/$tree"
  RUSTFLAGS="$(flags "$kind") -C profile-use=$work/$form-$kind.profdata" TMPDIR=$temps cargo rustc --release --locked --target-dir "use-$form-$kind" --bin MoruMori-1 -- \
    -C save-temps=yes -C link-arg=-fuse-ld=lld --print link-args > "$temps/link" 2> "$temps/log" || { tail -40 "$temps/log" >&2; exit 255; }
  link=$(grep -E 'cc"? .*-fuse-ld=lld' "$temps/link" | tail -1) || { echo "$form, $kind: no link command from rustc" >&2; exit 255; }
  number=$p; [[ $tree == off ]] || number=$((p + 3))
  for ((i = shard * layouts; i < (shard + 1) * layouts; i++)); do
    eval "$link \"-Wl,--shuffle-sections=.text*=$((6 * i + number))\" -o \"\$at/plain/\$form.\$kind.\$i\""
    said=$("$at/plain/$form.$kind.$i" bench | tail -1)
    [[ ${said%% *} == "$nodes" ]] || { echo "$form, $kind, order $i: $said, not $nodes" >&2; exit 255; }
  done
  [[ $(sha256sum "$at/plain/$form.$kind".* | cut -d' ' -f1 | sort -u | wc -l) -eq "$layouts" ]] || { echo "$form, $kind: some orders are alike" >&2; exit 255; }
  echo "$form, $kind: $layouts orders, profile of bench $(pair "$shard" "$p"), $said"
  rm -rf "$temps" "use-$form-$kind"
  exit
fi

shard=$1 layouts=$2 nodes=$3 jobs=$4
root=$(rustc --print sysroot); host=$(rustc -vV | sed -n 's/^host: //p')
PROFDATA=$root/lib/rustlib/$host/bin/llvm-profdata; [[ -x $PROFDATA ]] || PROFDATA=$(command -v llvm-profdata); export PROFDATA
"$PROFDATA" --version | grep -Fq "LLVM version $(rustc -vV | sed -n 's/^LLVM version: //p')" || { echo "llvm-profdata is of another LLVM than rustc" >&2; exit 1; }
kinds=(v3); has=" $(grep -m1 '^flags' /proc/cpuinfo || true) "
if [[ $(uname -m) == aarch64 ]]; then kinds=(arm)
elif [[ $has == *" avx512_vnni "* && $has == *" avx512_bitalg "* && $has == *" avx512_vbmi2 "* && $has == *" avx512vbmi "* ]]; then kinds+=(v4); fi
rm -rf work plain; mkdir -p work plain
# This tree with the engine's files as they were: the tool itself is the same in both.
for tree in back off; do
  mkdir "work/$tree"; git archive HEAD | tar x -C "work/$tree"
  case $tree in back) from=$BACK ;; off) from=$OFF ;; esac
  git diff "$BACK" "$from" -- src | (cd "work/$tree" && patch -p1 --no-backup-if-mismatch) > "work/$tree.patch"
  ! grep -qi "fuzz\|fail" "work/$tree.patch" || { cat "work/$tree.patch" >&2; exit 1; }
done
echo "off and back differ by $(diff -r work/back/src work/off/src | grep -c '^[<>]') lines"
for kind in "${kinds[@]}"; do for tree in off back; do echo "$tree $kind $shard $nodes"; done; done | xargs -P "$jobs" -L 1 bash "$0" record
for kind in "${kinds[@]}"; do for p in 1 2 3; do for tree in off back; do echo "$tree $p $kind $shard $nodes $layouts"; done; done; done | xargs -P "$jobs" -L 1 bash "$0" use
rm -rf work
