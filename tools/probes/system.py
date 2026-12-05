#!/usr/bin/env python3
"""Probe the GO:KEYS's System Common and a sound's layer switching, using the
JUNO-DS map (MIDI Implementation, "System Common", "Patch Common", "Patch TMT").

    python3 tools/probes/system.py read                 # read only
    python3 tools/probes/system.py tmt --switch 0       # by ear, 20 s, restores
    python3 tools/probes/system.py remain --via pc      # by ear, 20 s

`tmt`: part 1's layers 1 and 2 an octave apart, velocity layers Off, layer 1
on control values 1-63 and layer 2 on 64-127, and the red pad's route moving
"Layer switch" (destination 28) at +63 on both. `--switch` sets the sound's
TMT Control Switch (Patch Common `28`), which Roland says the route needs.

`remain`: while a chord is held, part 1 changes to Pop Organ 1 at 5 s, by
program change (`--via pc`, as the app picks part 1's sound) or by writing
the part's patch (`--via sysex`, as for the other parts); back at 15 s. Says
whether the held notes outlive the change (System Common `07`, Patch Remain).
"""

import argparse
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from mfx import Keyboard, hexs  # noqa: E402

SYSTEM = [0x02, 0x00, 0x00, 0x00]
COMMON = [0x11, 0x00, 0x00, 0x00]  # part 1's temporary patch
MIX = [0x11, 0x00, 0x10, 0x00]
TONE = [[0x11, 0x00, 0x20 + 2 * t, 0x00] for t in range(4)]
COMMON_SIZE, MIX_SIZE, TONE_SIZE = 0x50, 0x29, 0x9A
PART1 = [0x10, 0x00, 0x20, 0x00]
ORGAN = (87, 64, 122 - 1)  # Pop Organ 1: MSB, LSB, program - 1
LAYER_SWITCH = 28
RED_PAD = 98  # SYS CTRL 1, CC 1 on this GO:KEYS


def at(base, offset):
    return [*base[:3], base[3] + offset]


def countdown(seconds, events=()):
    """Tick each second, running events[(second, label, action)] on time."""
    todo = sorted(events)
    for s in range(seconds):
        while todo and todo[0][0] == s:
            _, label, action = todo.pop(0)
            action()
            print(f"  {s:>2} s  {label}", flush=True)
        time.sleep(1)


def cmd_read(kb, _):
    sc = kb.read(SYSTEM, 0x1E)
    print("System Common:", hexs(sc))
    print(f"  Scale Tune Switch (06): {sc[6]}  Patch Remain (07): {sc[7]}")
    common = kb.read(COMMON, COMMON_SIZE)
    print("Part 1:", bytes(common[:12]).decode(errors="replace"),
          f" TMT Control Switch (28): {common[0x28]}")


def cmd_tmt(kb, args):
    common = kb.read(COMMON, COMMON_SIZE)
    mix = kb.read(MIX, MIX_SIZE)
    tones = [kb.read(t, TONE_SIZE) for t in TONE]
    if None in (common, mix, *tones) or any(None in b for b in (common, mix, *tones)):
        sys.exit("Couldn't read part 1's sound; nothing written.")
    try:
        kb.write(at(MIX, 0x04), [0])  # velocity layers Off
        for t, (on, lo, hi) in enumerate([(1, 1, 63), (1, 64, 127), (0, 1, 127), (0, 1, 127)]):
            kb.write(at(MIX, 0x05 + 9 * t), [on, 0, 127, 0, 0, lo, hi, 0, 0])
        kb.write(at(TONE[1], 0x01), [64 + 12])  # layer 2 an octave up
        kb.write(at(COMMON, 0x2B), [RED_PAD, LAYER_SWITCH, 127, 0, 64, 0, 64, 0, 64])
        for t in (0, 1):  # route 1, target 1: both layers follow it
            kb.write(at(TONE[t], 0x17), [1, 0, 0, 0])
        kb.write(at(COMMON, 0x28), [args.switch])
        print("Playing for 20 s.", flush=True)
        countdown(20)
    finally:
        kb.write(COMMON, common)
        kb.write(MIX, mix)
        for t, block in zip(TONE, tones):
            kb.write(t, block)
        print("Part 1's sound put back.")


def cmd_remain(kb, args):
    part = kb.read(PART1, 0x07)
    if not part or None in part:
        sys.exit("Couldn't read part 1; nothing written.")
    back = tuple(part[4:7])

    def pick(patch):
        msb, lsb, pc = patch
        if args.via == "pc":
            kb.send([0xB0, 0x00, msb])
            kb.send([0xB0, 0x20, lsb])
            kb.send([0xC0, pc])
        else:
            kb.write(at(PART1, 0x04), [msb, lsb, pc])

    print("Playing for 20 s.", flush=True)
    try:
        countdown(20, [(5, "part 1 -> organ", lambda: pick(ORGAN)),
                       (15, "part 1 -> its sound again", lambda: pick(back))])
    finally:
        pick(back)


def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", default="GO:KEYS")
    sub = ap.add_subparsers(dest="command", required=True)
    sub.add_parser("read", help="read only")
    tmt = sub.add_parser("tmt", help="by ear: the red pad switching layers")
    tmt.add_argument("--switch", type=int, choices=(0, 1), required=True)
    remain = sub.add_parser("remain", help="by ear: held notes across a sound change")
    remain.add_argument("--via", choices=("pc", "sysex"), required=True)
    args = ap.parse_args()
    kb = Keyboard(args.port)
    {"read": cmd_read, "tmt": cmd_tmt, "remain": cmd_remain}[args.command](kb, args)


if __name__ == "__main__":
    main()
