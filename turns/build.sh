#!/usr/bin/env bash
# build.sh SHARD LAYOUTS NODES JOBS: plain/FORM.KIND.SEED, each form built as our release is: its flags, and a profile of its own.
#   forms   off    4b330414, without the two commits
#           again  off once more, with the next profile and other orders: the control
#           both   with 4095ff97 and 00531946
#           whole  with 0521a4c5 too (new layout, same tree)
#   kinds   v3, and v4 where the processor has it, with the flags of scripts/ccrl.py; arm on ARM
# The release's profile is that of `bench 13` and `bench 15`. The gain of these commits moved with the profile more than its margin
# (-0.49 and -0.13%), so each runner takes another pair of depths, and a form is linked in LAYOUTS orders of its functions.
# Every program has to walk a bench of NODES nodes, or this stops.
set -euo pipefail
OFF=4b330414691690be42fb373b8228bd95f7f88ce2 BOTH=0053194656faa220d1496307b4b8f1517fca8b48 WHOLE=0521a4c58fc7926142e182304eae3e43c4f64110
PAIRS=("13 15" "12 15" "13 16" "12 14" "13 14" "14 15")
ARM_FLAGS='-C target-cpu=generic' V3='-C target-cpu=x86-64-v3'
V4='-C target-cpu=x86-64-v4 -C target-feature=+avx512vnni,+avx512vbmi,+avx512vbmi2,+avx512bitalg'

flags() { case $1 in v3) echo "$V3" ;; v4) echo "$V4" ;; arm) echo "$ARM_FLAGS" ;; esac; }
tree() { [[ $1 == again ]] && echo off || echo "$1"; }
number() { case $1 in off) echo 0 ;; again) echo 1 ;; both) echo 2 ;; whole) echo 3 ;; esac; }
work=$PWD/work

if [[ ${1:-} == record ]]; then # the program that counts, and what it counts; `off` for the control as well
  form=$2 kind=$3 shard=$4 nodes=$5; cd "$work/$form"
  RUSTFLAGS="$(flags "$kind") -C profile-generate=$work/unused" cargo build --release --locked --target-dir "gen-$kind" --bin MoruMori-1 > "gen-$kind.log" 2>&1 || { tail -40 "gen-$kind.log" >&2; exit 255; }
  for f in $form $([[ $form == off ]] && echo again); do
    raw=$work/raw-$f-$kind; mkdir -p "$raw"
    for depth in ${PAIRS[(shard + $([[ $f == again ]] && echo 1 || echo 0)) % ${#PAIRS[@]}]}; do
      said=$(LLVM_PROFILE_FILE="$raw/$depth-%m.profraw" "gen-$kind/release/MoruMori-1" bench "$depth" | tail -1)
      [[ $depth != 13 || ${said%% *} == "$nodes" ]] || { echo "$f, $kind, counting: $said, not $nodes" >&2; exit 255; }
    done
    "$PROFDATA" merge -o "$work/$f-$kind.profdata" "$raw"
  done
  exit
fi

if [[ ${1:-} == use ]]; then # built with its counts, then linked again and again
  form=$2 kind=$3 shard=$4 nodes=$5 layouts=$6; temps=$work/temps-$form-$kind; mkdir -p "$temps"; at=$PWD; cd "$work/$(tree "$form")"
  RUSTFLAGS="$(flags "$kind") -C profile-use=$work/$form-$kind.profdata" TMPDIR=$temps cargo rustc --release --locked --target-dir "use-$form-$kind" --bin MoruMori-1 -- \
    -C save-temps=yes -C link-arg=-fuse-ld=lld --print link-args > "$temps/link" 2> "$temps/log" || { tail -40 "$temps/log" >&2; exit 255; }
  link=$(grep -E 'cc"? .*-fuse-ld=lld' "$temps/link" | tail -1) || { echo "$form, $kind: no link command from rustc" >&2; exit 255; }
  for ((i = shard * layouts; i < (shard + 1) * layouts; i++)); do
    eval "$link \"-Wl,--shuffle-sections=.text*=$((4 * i + $(number "$form") + 1))\" -o \"\$at/plain/\$form.\$kind.\$i\""
    said=$("$at/plain/$form.$kind.$i" bench | tail -1)
    [[ ${said%% *} == "$nodes" ]] || { echo "$form, $kind, order $i: $said, not $nodes" >&2; exit 255; }
  done
  [[ $(sha256sum "$at/plain/$form.$kind".* | cut -d' ' -f1 | sort -u | wc -l) == "$layouts" ]] || { echo "$form, $kind: some orders are alike" >&2; exit 255; }
  echo "$form, $kind: $layouts orders, profile of bench ${PAIRS[(shard + $([[ $form == again ]] && echo 1 || echo 0)) % ${#PAIRS[@]}]}, $said"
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
# This tree with the engine's files as they were: the tool itself is the same in all.
for form in whole both off; do
  mkdir "work/$form"; git archive HEAD | tar x -C "work/$form"
  case $form in whole) from=$WHOLE ;; both) from=$BOTH ;; off) from=$OFF ;; esac
  git diff "$WHOLE" "$from" -- src | (cd "work/$form" && patch -p1 --no-backup-if-mismatch) > "work/$form.patch"
  ! grep -qi "fuzz\|fail" "work/$form.patch" || { cat "work/$form.patch" >&2; exit 1; }
done
echo "forms differ from whole by: $(for f in both off; do echo "$f $(diff -r work/whole/src "work/$f/src" | grep -c '^[<>]') lines"; done | paste -sd, -)"
for kind in "${kinds[@]}"; do for form in off both whole; do echo "$form $kind $shard $nodes"; done; done | xargs -P "$jobs" -L 1 bash "$0" record
for kind in "${kinds[@]}"; do for form in off again both whole; do echo "$form $kind $shard $nodes $layouts"; done; done | xargs -P "$jobs" -L 1 bash "$0" use
rm -rf work
