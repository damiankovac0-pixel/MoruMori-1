"""wbuild.py SOURCE NAME SWITCH BENCH ORDERS: one plain Windows build (AVX2, as the released file's half for most processors) with the switch on,
in several orders of its functions: exe/NAME.0 as the compiler lays them, the others drawn (the same orders for every NAME, as far as the names agree)."""
import os, random, re, struct, subprocess, sys
from pathlib import Path
src, name, switch, bench, orders = Path(sys.argv[1]).resolve(), sys.argv[2], sys.argv[3], sys.argv[4], int(sys.argv[5])
out = Path("exe").resolve(); out.mkdir(exist_ok=True)
p = src / "src/params.rs"; text = p.read_bytes().decode()
if switch != "none":
    assert text.count(f"    {switch} = 0, 0, 1;") == 1, switch
    p.write_bytes(text.replace(f"    {switch} = 0, 0, 1;", f"    {switch} = 1, 0, 1;").encode())
env = os.environ | {"RUSTFLAGS": "-C target-cpu=x86-64-v3 -C target-feature=+crt-static"}

def functions(obj):
    """The names of the functions that have a section of their own in a COFF object (the big kind or the plain one)."""
    b = obj.read_bytes(); machine, n = struct.unpack_from("<HH", b, 0)
    if machine == 0 and n == 0xFFFF: n, table, count = struct.unpack_from("<III", b, 44); at, size = 56, 20
    else: table, count, extra = struct.unpack_from("<IIH", b, 8); at, size = 20 + extra, 18
    strings = table + count * size; word = lambda o: b[strings + o:b.index(0, strings + o)].decode()
    code = []
    for i in range(n):
        raw = b[at + 40 * i:at + 40 * i + 8].rstrip(b"\0").decode(); code.append((word(int(raw[1:])) if raw[:1] == "/" else raw).startswith(".text"))
    names, i = {}, 0
    while i < count:
        o = table + i * size; label = word(struct.unpack_from("<I", b, o + 4)[0]) if b[o:o + 4] == b"\0\0\0\0" else b[o:o + 8].rstrip(b"\0").decode()
        value, = struct.unpack_from("<I", b, o + 8); section, = struct.unpack_from("<i" if size == 20 else "<h", b, o + 12); kind, = struct.unpack_from("<H", b, o + size - 4)
        if section > 0 and kind == 0x20 and value == 0 and code[section - 1]: names.setdefault(section, label)
        i += 1 + b[o + size - 1]
    return [names[k] for k in sorted(names)]

def build(*link):
    r = subprocess.run(["cargo", "rustc", "--release", "--locked", "--bin", "MoruMori-1", "--", "-Clinker=rust-lld", "-Csave-temps=yes", *link], cwd=src, env=env, capture_output=True, text=True)
    if r.returncode: sys.exit(r.stderr[-4000:])

seen = set()
for k in range(orders):
    if k == 0: build()
    else:
        o = sorted(names); random.Random(k).shuffle(o); f = src / f"order{k}.txt"; f.write_text("\n".join(o)); build(f"-Clink-arg=/order:@{f}")
    exe = (src / "target/release/MoruMori-1.exe").read_bytes(); (out / f"{name}.{k}.exe").write_bytes(exe); seen.add(exe)
    if k == 0:
        obj = max((src / "target/release/deps").glob("*.o"), key=lambda f: f.stat().st_size); names = functions(obj); print(f"{len(names)} functions in {obj.name}", flush=True)
    got = subprocess.run([out / f"{name}.{k}.exe", "bench"], capture_output=True, text=True).stdout.split("\n")[-2]
    print(name, k, got, flush=True); assert got.split()[0] == bench, f"another tree than on Linux: {bench}"
assert len(seen) == orders, f"{len(seen)} different files, not {orders}"
