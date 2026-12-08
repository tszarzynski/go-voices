#!/usr/bin/env python3
"""Look for a Super Layer (or any layering setting) the GO:KEYS keeps that the
JUNO-DS map doesn't name. Read only: nothing is written to the keyboard.

    python3 tools/probes/layers.py read [--label NAME]   # snapshot to JSON
    python3 tools/probes/layers.py diff A.json B.json    # what changed

`read` reads the Setup, Performance Common, and every part's MIDI, Part and
Zone blocks and the Performance Controller (JUNO-DS MIDI Implementation,
pp. 20-27), prints any reserved byte that isn't 0, and saves it all. Take a
snapshot, do something on the keyboard's panel, take another, and `diff`
them: a byte that moves with a layering action and isn't in the map is a
setting the GO:KEYS keeps of its own.
"""

import argparse
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from mfx import Keyboard, hexs  # noqa: E402

# Name, address, size, reserved offsets (JUNO-DS map).
BLOCKS = [
    ("setup", [0x01, 0x00, 0x00, 0x00], 0x34,
     [0x0F, 0x10, 0x11, 0x14, 0x16, 0x1A, 0x22, 0x25, *range(0x29, 0x33)]),
    ("common", [0x10, 0x00, 0x00, 0x00], 0x38, [0x0E, 0x0F, *range(0x20, 0x30)]),
    ("controller", [0x10, 0x00, 0x60, 0x00], 0x5A, []),
]
for n in range(16):
    BLOCKS += [
        (f"midi {n + 1}", [0x10, 0x00, 0x10 + n, 0x00], 0x0C, [0x02, 0x03]),
        (f"part {n + 1}", [0x10, 0x00, 0x20 + n, 0x00], 0x31, [0x17, 0x18, 0x1A]),
        (f"zone {n + 1}", [0x10, 0x00, 0x50 + n, 0x00], 0x1B, [0x02, 0x0E, 0x0F, 0x1A]),
    ]


def cmd_read(kb, args):
    snap = {}
    for name, address, size, reserved in BLOCKS:
        data = kb.read(address, size)
        snap[name] = data
        if data is None:
            print(f"{name:12} no answer")
            continue
        odd = [f"{o:02X}={data[o]}" for o in reserved if o < size and data[o] not in (0, None)]
        if odd or name in ("setup", "common"):
            print(f"{name:12} {hexs(data)}")
        if odd:
            print(f"{'':12} reserved, not 0: {' '.join(odd)}")
    path = Path(f"layers-{args.label or time.strftime('%H%M%S')}.json")
    path.write_text(json.dumps(snap))
    print(f"Saved {path.resolve()}")


def cmd_diff(_, args):
    a, b = (json.loads(Path(p).read_text()) for p in (args.a, args.b))
    reserved = {name: set(r) for name, _, _, r in BLOCKS}
    changed = False
    for name in a:
        for offset, (x, y) in enumerate(zip(a[name] or [], b[name] or [])):
            if x != y:
                changed = True
                mark = "  (reserved)" if offset in reserved[name] else ""
                print(f"{name:12} {offset:02X}: {x} -> {y}{mark}")
    if not changed:
        print("Nothing changed.")


def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", default="GO:KEYS")
    sub = ap.add_subparsers(dest="command", required=True)
    read = sub.add_parser("read", help="read only: snapshot")
    read.add_argument("--label")
    diff = sub.add_parser("diff", help="compare two snapshots")
    diff.add_argument("a")
    diff.add_argument("b")
    args = ap.parse_args()
    if args.command == "diff":
        cmd_diff(None, args)
    else:
        cmd_read(Keyboard(args.port), args)


if __name__ == "__main__":
    main()
