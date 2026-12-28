#!/usr/bin/env bash
# build.sh FIRST_SEED LAYOUTS NODES SHARD: this tree with the flags of our two releases for x86 (the wider one only where the processor
# has it), each in LAYOUTS orders of its functions: plain/KIND.SEED. The compiler runs once a kind, only the linker again.
# Every build has to walk a bench of NODES nodes, or this stops. The wider kind passes the tests first, on the first runner the other too.
set -euo pipefail
first=$1; layouts=$2; nodes=$3; shard=$4; mkdir -p plain
declare -A flags=([v3]='-C target-cpu=x86-64-v3')
has=" $(grep -m1 '^flags' /proc/cpuinfo) "
if [[ $has == *" avx512_vnni "* && $has == *" avx512_bitalg "* && $has == *" avx512_vbmi2 "* && $has == *" avx512vbmi "* ]]; then
  flags[v4]='-C target-cpu=x86-64-v4 -C target-feature=+avx512vnni,+avx512vbmi,+avx512vbmi2,+avx512bitalg'
fi
for kind in "${!flags[@]}"; do
  temps=$PWD/temps-$kind; mkdir -p "$temps"
  if [[ $kind == v4 || $shard == 0 ]]; then
    RUSTFLAGS=${flags[$kind]} cargo test --release --locked --target-dir "target-$kind" --bin MoruMori-1 > "test-$kind" 2>&1 || { tail -40 "test-$kind" >&2; exit 1; }
    echo "$kind: $(grep 'test result' "test-$kind")"
  fi
  RUSTFLAGS=${flags[$kind]} TMPDIR=$temps cargo rustc --release --locked --target-dir "target-$kind" --bin MoruMori-1 -- \
    -C save-temps=yes -C link-arg=-fuse-ld=lld --print link-args > "link-$kind" 2> "log-$kind" || { cat "log-$kind" >&2; exit 1; }
  link=$(grep -E 'cc"? .*-fuse-ld=lld' "link-$kind" | tail -1) || { echo "$kind: no link command from rustc" >&2; exit 1; }
  for ((i = first; i < first + layouts; i++)); do
    eval "$link \"-Wl,--shuffle-sections=.text*=$((i + 1))\" -o \"\$PWD/plain/\$kind.\$i\""
    said=$("plain/$kind.$i" bench | tail -1)
    [[ ${said%% *} == "$nodes" ]] || { echo "$kind, order $i: $said, not $nodes" >&2; exit 1; }
  done
  [[ $(sha256sum plain/"$kind".* | cut -d' ' -f1 | sort -u | wc -l) == "$layouts" ]] || { echo "$kind: some orders are alike" >&2; exit 1; }
  echo "$kind: $layouts orders, $said"
done
