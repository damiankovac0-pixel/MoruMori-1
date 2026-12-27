#!/usr/bin/env bash
# build.sh SOURCE SETS FIRST_SEED LAYOUTS JOBS: "off" and each set of sets.txt as a plain build of its own in LAYOUTS orders of
# its functions, plain/NAME.SEED. The compiler runs once a set; only the linker runs again and draws the order by the seed.
# Every build has to walk the same tree in all its orders, or this stops.
set -euo pipefail
if [[ ${1:-} != one ]]; then
  src=$(realpath "$1"); sets=$(realpath "$2"); mkdir -p plain
  all=$(sed -n 's/^all  *//p' "$sets")
  { echo "off"; grep -vE '^(#|all |pair |[[:space:]]*$)' "$sets"; } | while read -r name on; do on=${all:+$all,}$on; on=${on%,}; echo "$name ${on:-none}"; done |
    xargs -P "$5" -L 1 bash "$0" one "$src" "$3" "$4"
  exit
fi
src=$2; first=$3; layouts=$4; name=$5; on=${6/#none/}; out=$PWD/plain; mine=$PWD/build-$name
rm -rf "$mine"; mkdir -p "$mine/temps"; tar -C "$src" --exclude=./.git --exclude=./target -cf - . | tar -C "$mine" -xf -
for n in ${on//,/ }; do
  sed -i "s/^    $n = 0, 0, 1;/    $n = 1, 0, 1;/" "$mine/src/params.rs"
  grep -q "^    $n = 1, 0, 1;" "$mine/src/params.rs" || { echo "$name: no switch '$n = 0, 0, 1' in params.rs" >&2; exit 255; }
done
cd "$mine"
TMPDIR=$mine/temps cargo rustc --release --locked --bin MoruMori-1 -- -C save-temps=yes -C link-arg=-fuse-ld=lld --print link-args > link.txt 2> log.txt || { cat log.txt >&2; exit 255; }
link=$(grep -E 'cc"? .*-fuse-ld=lld' link.txt | tail -1); [[ $link ]] || { echo "$name: no link command from rustc" >&2; exit 255; }
before=
for ((i = first; i < first + layouts; i++)); do
  eval "$link \"-Wl,--shuffle-sections=.text*=$((i + 1))\" -o \"\$out/\$name.\$i\"" || exit 255
  nodes=$("$out/$name.$i" bench | tail -1 | cut -d' ' -f1)
  [[ -z $before || $before == "$nodes" ]] || { echo "$name: order $i walks another tree" >&2; exit 255; }; before=$nodes
done
kinds=$(cd "$out" && sha256sum "$name".* | cut -d' ' -f1 | sort -u | wc -l)
[[ $kinds == "$layouts" ]] || { echo "$name: $kinds different programs, not $layouts" >&2; exit 255; }
echo "$name (${on:-no switch}): bench $before, $layouts orders"; cd "$out"; rm -rf "$mine"
