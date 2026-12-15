#!/usr/bin/env python3
"""Index which waves each sound plays, for searching by them and marking
those whose waves the GO:KEYS lacks. Silent: it works on a part nobody
plays (part 8) and puts its sound back after.

    python3 tools/probes/sounds.py time --count 10   # a few, timed
    python3 tools/probes/sounds.py index             # every sound, resumable
    python3 tools/probes/sounds.py dump 87.72.45 ...  # whole sounds, or --category BTS

For each sound (`catalogue/data/patches.tsv`): picks it, then reads its
tone mix table (each layer's switch) and each layer's wave: group type,
group, left and right number (tone `27`-`33`, four 4-bit bytes each). Kept
in `tools/probes/sound-index.json` as it goes: a stopped run carries on.

`dump` reads all of each sound the app's Layers tab can edit: its common
block, tone mix table and four tones, byte for byte at Roland's offsets
(`shared/src/layer.rs`), into `tools/probes/sound-dumps.json`: what a
preset's layer edits keep as `was`.
"""

import argparse
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from mfx import Keyboard, plus  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
PATCHES = ROOT / "catalogue/data/patches.tsv"
OUT = Path(__file__).parent / "sound-index.json"
SETTLE = 0.15  # s for the keyboard to load a sound before reading it
MIX_SIZE = 0x29
WAVE_AT, WAVE_SIZE = 0x27, 13  # group type, then group, left, right
DUMPS = Path(__file__).parent / "sound-dumps.json"
COMMON_SIZE, TONE_SIZE = 0x50, 128 + 0x1A  # `layer::COMMON_SIZE`, `layer::TONE_SIZE`


def performance_part(n):
    return [0x10, 0x00, 0x20 + n - 1, 0x00]


def sound(n, offset):
    """Part n's temporary sound, at `offset` (`00 10 00`, the mix table;
    `00 20 00` + 2(t - 1), tone t)."""
    return [0x11 + (n - 1) // 4, ((n - 1) % 4) * 0x20, offset, 0x00]


def word(nibbles):
    return sum(n << shift for n, shift in zip(nibbles, (12, 8, 4, 0)))


def patches():
    for line in PATCHES.read_text().splitlines():
        name, category, msb, lsb, pc = line.split("\t")[:5]
        yield f"{msb}.{lsb}.{pc}", name, category, (int(msb), int(lsb), int(pc))


def read_sound(kb, part):
    mix = kb.read(sound(part, 0x10), MIX_SIZE)
    if not mix or None in mix:
        return None
    layers = []
    for tone in range(4):
        data = kb.read(plus(sound(part, 0x20 + 2 * tone), WAVE_AT), WAVE_SIZE)
        if not data or None in data:
            return None
        layers.append({
            "on": mix[5 + 9 * tone] == 1,
            "group_type": data[0],
            "group": word(data[1:5]),
            "left": word(data[5:9]),
            "right": word(data[9:13]),
        })
    return layers


def run(kb, args, limit=None):
    part = performance_part(args.part)
    before = kb.read(plus(part, 0x04), 3)
    if not before or None in before:
        sys.exit(f"Couldn't read part {args.part}; nothing written.")
    index = json.loads(OUT.read_text()) if OUT.exists() and limit is None else {}
    todo = [p for p in patches() if p[0] not in index][:limit]
    start, failed = time.time(), []
    try:
        for n, (key, name, category, (msb, lsb, pc)) in enumerate(todo, 1):
            kb.write(plus(part, 0x04), [msb, lsb, pc - 1])
            time.sleep(SETTLE)
            layers = read_sound(kb, args.part)
            if layers is None:
                failed.append(key)
                continue
            index[key] = {"name": name, "category": category, "layers": layers}
            if limit is None and n % 25 == 0:
                OUT.write_text(json.dumps(index))
                left = (time.time() - start) / n * (len(todo) - n)
                print(f"  {n}/{len(todo)}, about {left / 60:.0f} min left", flush=True)
            if limit is not None:
                on = [f"{l['group']}:{l['left']}" for l in layers if l["on"]]
                print(f"  {key} {name!r}: {', '.join(on)}", flush=True)
    finally:
        kb.write(plus(part, 0x04), before)
        if limit is None:
            OUT.write_text(json.dumps(index))
    took = time.time() - start
    print(f"{len(todo) - len(failed)} read in {took:.1f} s ({took / max(1, len(todo)):.2f} s each);"
          f" {len(failed)} failed {failed or ''}. Part {args.part}'s sound put back.")
    if limit is not None:
        total = sum(1 for _ in patches())
        print(f"All {total}: about {took / max(1, len(todo)) * total / 60:.0f} min.")


def dump(kb, args):
    """Read whole sounds (`args.sounds`, or every one in `args.category`) on
    a silent part, then put its sound back; kept by "MSB.LSB.PC"."""
    part = performance_part(args.part)
    before = kb.read(plus(part, 0x04), 3)
    if not before or None in before:
        sys.exit(f"Couldn't read part {args.part}; nothing written.")
    dumps = json.loads(DUMPS.read_text()) if DUMPS.exists() else {}
    todo = [p for p in patches() if p[0] in args.sounds or p[2] == args.category]
    failed = []
    try:
        for key, name, category, (msb, lsb, pc) in todo:
            kb.write(plus(part, 0x04), [msb, lsb, pc - 1])
            time.sleep(SETTLE)
            blocks = {"common": kb.read(sound(args.part, 0x00), COMMON_SIZE),
                      "mix": kb.read(sound(args.part, 0x10), MIX_SIZE),
                      **{f"tone-{t + 1}": kb.read(sound(args.part, 0x20 + 2 * t), TONE_SIZE) for t in range(4)}}
            if any(not data or None in data for data in blocks.values()):
                failed.append(key)
                continue
            dumps[key] = {"name": name, "category": category, **blocks}
            print(f"  {key} {name!r}", flush=True)
    finally:
        kb.write(plus(part, 0x04), before)
        DUMPS.write_text(json.dumps(dumps, indent=0))
    print(f"{len(todo) - len(failed)} read, {len(failed)} failed {failed or ''}. Part {args.part}'s sound put back.")


def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", default="GO:KEYS")
    ap.add_argument("--part", type=int, default=8, choices=range(1, 17))
    sub = ap.add_subparsers(dest="command", required=True)
    timed = sub.add_parser("time", help="silent: a few sounds, timed")
    timed.add_argument("--count", type=int, default=10)
    sub.add_parser("index", help="silent: every sound's waves, on part 8, resumable")
    dumped = sub.add_parser("dump", help="silent: whole sounds, on part 8")
    dumped.add_argument("sounds", nargs="*", help='"MSB.LSB.PC", as patches.tsv')
    dumped.add_argument("--category", help="every sound of a category, as BTS")
    args = ap.parse_args()
    kb = Keyboard(args.port)
    if args.command == "dump":
        dump(kb, args)
    else:
        run(kb, args, args.count if args.command == "time" else None)


if __name__ == "__main__":
    main()
