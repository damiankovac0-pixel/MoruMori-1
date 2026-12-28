"""shape.py IN.nnue OUT.nnue PAIRS:K[,PAIRS:K...]   (from the root of the source, whose train/ knows the file)
Another shape of a network, for timing only. Each step changes the width by PAIRS pairs of products (of today's 512) and makes the
threat rows K numbers wide.
- Narrower (PAIRS below 0, K below what it was): the pairs that weigh least in the layers behind, and the last columns of the threat
  rows, are left out. That is another network, worse than one trained in this shape, and it walks another tree.
- Wider (PAIRS above 0, K above): copies of pairs that see no threats share the weights behind them with the original, new threat
  columns are zero. Every answer stays the same to the last unit, so the tree does too, and the time is the price of the shape.
So a narrow network and the same made wide again differ in nothing but the time."""
import os, struct, sys
import numpy as np
sys.path.insert(0, "train")
import lean_file as LF
import own_drawers as OD


def change(data, pairs, wide):
    out = b""
    for net, own in OD.networks(data):
        hidden, buckets, _, k = LF.shape(net)
        h, piece = hidden // 2, buckets * 768 * hidden
        a = np.frombuffer(net, "i1", offset=own.size)
        rows, bias = a[:piece].reshape(-1, hidden), np.frombuffer(a[piece:piece + 2 * hidden].tobytes(), "<i2")
        at, each = piece + 2 * hidden, 16 * hidden + 64 + 1024 + 128 + 64 + 4
        heads = [a[at + i * each:at + (i + 1) * each] for i in range(8)]
        threats = a[at + 8 * each:].reshape(-1, k)
        if pairs >= 0:
            quads = np.sort(np.random.default_rng(1).permutation(np.arange(k // 4, h // 4))[:pairs // 4])
            copies, keep = (quads[:, None] * 4 + np.arange(4)).ravel(), np.arange(h)
        else:
            weight = sum(np.abs(x[:16 * hidden].reshape(16, hidden).astype(float)).sum(0) for x in heads)
            weight = (weight[:h] + weight[h:]).reshape(-1, 4).sum(1)
            weight[:k // 4] = 1e18  # the pairs that see threats stay
            order = np.argsort(weight, kind="stable")  # groups can weigh the same at the border, and other sorts order equals by the processor
            quads = np.sort(order[-pairs // 4:])
            print("left out, groups of four products:", *np.sort(order[:-pairs // 4]))
            keep, copies = (quads[:, None] * 4 + np.arange(4)).ravel(), np.zeros(0, int)
        order = np.concatenate([keep, copies, keep + h, copies + h])
        h2 = len(order) // 2
        body = rows[:, order].tobytes() + bias[order].tobytes()
        for x in heads:
            first = x[:16 * hidden].reshape(16, hidden).astype(int)
            new = first[:, order].copy()
            for v in (0, 1):
                c = first[:, v * h + copies]
                new[:, v * h2 + len(keep):v * h2 + h2] = c >> 1
                new[:, v * h2 + np.searchsorted(keep, copies)] = c - (c >> 1)
            body += new.astype("i1").tobytes() + x[16 * hidden:].tobytes()
        t = np.zeros((len(threats), wide), "i1")
        t[:, :min(k, wide)] = threats[:, :wide]
        head = bytearray(net[:own.size])
        head[8:12], head[60:64] = struct.pack("<I", 2 * h2), struct.pack("<I", wide)
        out += bytes(head) + body + t.tobytes()
        print(f"{hidden}/{k} -> {2 * h2}/{wide}")
    return out


data = open(sys.argv[1], "rb").read()
for step in sys.argv[3].split(","):
    data = change(data, *map(int, step.split(":")))
with open(sys.argv[2], "wb") as f:
    f.write(LF.make_lean(data))
