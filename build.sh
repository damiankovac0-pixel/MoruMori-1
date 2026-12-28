#!/usr/bin/env bash
# build.sh SOURCE SETS FIRST_SEED LAYOUTS JOBS: "off" (the network of the source) and each shape of sets.txt as a plain build of its
# own in LAYOUTS orders of its functions, plain/NAME.SEED. The compiler runs once a shape; only the linker runs again and draws the
# order by the seed. The network of a shape is made here from the one in the source (shape.py), no file of it is kept anywhere.
# All networks are made first, and each has to have the sha256 written down for it in sets.txt, or this stops before any build.
# Every build has to walk the tree written down for it there, in all its orders, or this stops too.
# TRY=1: no linking by order, the one program is copied (for a machine without lld).
set -euo pipefail
if [[ ${1:-} != one ]]; then
  src=$(realpath "$1"); sets=$(realpath "$2"); mkdir -p plain
  mkdir -p shapes; here=$PWD; wrong=
  while read -r name steps _ sum; do
    net=$here/shapes/$name.nnue; note=$here/shapes/$name.txt
    if [[ $steps == today ]]; then cp "$src/nets/MoruMori-1.nnue" "$net"; echo "the file of the source" > "$note"
    else (cd "$src" && python3 "$here/shape.py" nets/MoruMori-1.nnue "$net" "$steps") > "$note" 2>&1 || { cat "$note" >&2; exit 1; }; fi
    got=$(sha256sum "$net" | cut -d' ' -f1)
    [[ $got == "$sum" ]] || { wrong=1; echo "$name ($steps): another network file, sha256 $got, not $sum. How it was made here:" >&2; cat "$note" >&2; }
  done < <(grep -vE '^(#|pair |[[:space:]]*$)' "$sets")
  [[ -z $wrong ]] || { python3 -c 'import numpy, platform; print("numpy", numpy.__version__, platform.machine())' >&2; grep -m1 "model name" /proc/cpuinfo >&2; exit 1; }
  echo "every network file is the one written down"
  grep -vE '^(#|pair |[[:space:]]*$)' "$sets" |
    xargs -P "$5" -L 1 bash "$0" one "$src" "$3" "$4"
  exit
fi
src=$2; first=$3; layouts=$4; name=$5; steps=$6; bench=$7; here=$PWD; out=$PWD/plain; mine=$PWD/build-$name
rm -rf "$mine"; mkdir -p "$mine/temps"; tar -C "$src" --exclude=./.git --exclude=./target -cf - . | tar -C "$mine" -xf -
export MORUMORI_BUNDLE=$here/shapes/$name.nnue
cd "$mine"
if [[ ${TRY:-} ]]; then cargo build --release --locked 2> log.txt || { cat log.txt >&2; exit 255; }; else
TMPDIR=$mine/temps cargo rustc --release --locked --bin MoruMori-1 -- -C save-temps=yes -C link-arg=-fuse-ld=lld --print link-args > link.txt 2> log.txt || { cat log.txt >&2; exit 255; }
link=$(grep -E 'cc"? .*-fuse-ld=lld' link.txt | tail -1); [[ $link ]] || { echo "$name: no link command from rustc" >&2; exit 255; }
fi
for ((i = first; i < first + layouts; i++)); do
  if [[ ${TRY:-} ]]; then cp target/release/MoruMori-1 "$out/$name.$i"; else eval "$link \"-Wl,--shuffle-sections=.text*=$((i + 1))\" -o \"\$out/\$name.\$i\"" || exit 255; fi
  nodes=$("$out/$name.$i" bench | tail -1 | cut -d' ' -f1)
  [[ $nodes == "$bench" ]] || { echo "$name: order $i walks a tree of $nodes nodes, not of $bench" >&2; exit 255; }
done
kinds=$(cd "$out" && sha256sum "$name".* | cut -d' ' -f1 | sort -u | wc -l)
[[ ${TRY:-} || $kinds == "$layouts" ]] || { echo "$name: $kinds different programs, not $layouts" >&2; exit 255; }
echo "$name ($steps): bench $bench, $layouts orders"; cd "$out"; rm -rf "$mine"
