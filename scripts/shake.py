#!/usr/bin/env python3
"""Every tuned constant of the search a fifth of its value up or down, each by its own coin.

scripts/shake.py SEED [PERCENT] | scripts/put_params.py /dev/stdin --write

To ask what the constants are worth: a few such sets against the constants as they are. Left alone: entries
without a step, those at an end of their range, the clock (`tm_*`), what the network's score is worth (`men_share`,
`worth_seventh`, `fade`: the evaluation, not the search) and `lmp_few`, which does the same as `lmp_mul`. A whole
unit at least. The limits that constants put on each other are held by put_params.py."""
import random
import re
import sys
from pathlib import Path

NOT = {"men_share", "worth_seventh", "fade", "lmp_few"}
seed, percent = int(sys.argv[1]), int(sys.argv[2]) if len(sys.argv) > 2 else 20
coin = random.Random(seed)
text = (Path(__file__).resolve().parent.parent / "src/params.rs").read_text()
for name, *numbers in re.findall(r"^    (\w+) = (-?\d+), (-?\d+), (-?\d+), [\d.]+;", text, re.M):
    value, low, high = map(int, numbers)
    if name in NOT or name.startswith("tm_") or value in (low, high):
        continue
    step = max(1, (abs(value) * percent + 50) // 100)
    print(f"{name}={value + step * coin.choice((-1, 1))}")
