#!/usr/bin/env python3
"""Probe the GO:KEYS's drum kits, using the JUNO-DS map (MIDI Implementation,
"Drum Common", "Drum Tone").

    python3 tools/probes/drums.py kits              # which kits exist, by name
    python3 tools/probes/drums.py key --note 36     # read one key of part 8's kit
    python3 tools/probes/drums.py kit --pick 86 65 4  # read a whole kit, timed
    python3 tools/probes/drums.py ear --change pitch  # by ear, 20 s, on part 1
    python3 tools/probes/drums.py part --set cutoff   # a Part tab setting on a kit

`ear`: part 1 plays the 808 Kit. Play one kick key once a second for 20 s;
at 10 s the key played last changes (`--change`: pitch a fifth up, decay
short, or wave the TR909 Kick 1). Part 1's sound is put back after.

`kits` works on a part nobody plays (part 8 by default) and puts its sound
back after: nothing to hear. For each bank and program it first picks GM2's
Standard Kit, then the candidate, and reads the kit's name each time; a name
that differs from Standard's is a kit the keyboard has. Candidates: the
JUNO-DS's user (86/0), preset (86/64), DS (86/65) and GM (120/0) banks, each a
little past its JUNO-DS count, and 86/66 in case the GO:KEYS adds its own.
"""

import argparse
import json
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from mfx import Keyboard, hexs, plus, to_int  # noqa: E402

PART_STRIDE = to_int([0x00, 0x20, 0x00, 0x00])
DRUM = to_int([0x00, 0x10, 0x00, 0x00])
TONE_SIZE = to_int([0x00, 0x00, 0x01, 0x43])  # Roland sizes are 7-bit: 195 bytes
ONE_SHOT = to_int([0x00, 0x00, 0x01, 0x41])
STANDARD = (120, 0, 0)
CANDIDATES = (
    [(86, 0, pc) for pc in range(12)]
    + [(86, 64, pc) for pc in range(32)]
    + [(86, 65, pc) for pc in range(16)]
    + [(86, 66, pc) for pc in range(16)]
    + [(120, 0, pc) for pc in range(64)]
)
SETTLE = 0.15  # s for the keyboard to load a kit before reading it


def performance_part(n):
    return [0x10, 0x00, 0x20 + n - 1, 0x00]


def drum(n):  # part n's temporary drum kit
    return plus([0x11, 0x00, 0x00, 0x00], (n - 1) * PART_STRIDE + DRUM)


def drum_tone(n, note):
    return plus(drum(n), (0x10 + 2 * (note - 21)) << 7)


def text(data):
    if not data or None in data:
        return None
    return bytes(data).decode("ascii", errors="replace").rstrip()


def cmd_kits(kb, args):
    part = performance_part(args.part)
    before = kb.read(plus(part, 0x04), 3)
    if not before or None in before:
        sys.exit(f"Couldn't read part {args.part}; nothing written.")

    def name(patch):
        kb.write(plus(part, 0x04), list(patch))
        time.sleep(SETTLE)
        return text(kb.read(drum(args.part), 12))

    found = []
    try:
        standard = name(STANDARD)
        if standard is None:
            sys.exit("No kit name came back for GM2's Standard Kit.")
        print(f"Standard Kit reads as {standard!r}. Checking {len(CANDIDATES)} places…",
              flush=True)
        for msb, lsb, pc in CANDIDATES:
            if (msb, lsb, pc) != STANDARD:
                name(STANDARD)
            got = name((msb, lsb, pc))
            if got is not None and (got != standard or (msb, lsb, pc) == STANDARD):
                found.append({"msb": msb, "lsb": lsb, "program": pc + 1, "name": got})
                print(f"  {msb:>3} {lsb:>3} {pc + 1:>3}  {got}", flush=True)
    finally:
        kb.write(plus(part, 0x04), before)
    out = Path(f"drum-kits-{time.strftime('%Y%m%d-%H%M%S')}.json")
    out.write_text(json.dumps(found, indent=1))
    print(f"{len(found)} kits; written to {out}. Part {args.part}'s sound put back.")


def cmd_key(kb, args):
    kit = text(kb.read(drum(args.part), 12))
    tone = kb.read(drum_tone(args.part, args.note), TONE_SIZE)
    if not tone or None in tone:
        sys.exit(f"Couldn't read key {args.note} of part {args.part}'s kit.")
    print(f"Kit {kit!r}, key {args.note}: {text(tone[:12])!r}")
    print(hexs(tone))


def cmd_kit(kb, args):
    part = performance_part(args.part)
    before = kb.read(plus(part, 0x04), 3)
    if not before or None in before:
        sys.exit(f"Couldn't read part {args.part}; nothing written.")
    msb, lsb, program = args.pick
    try:
        kb.write(plus(part, 0x04), [msb, lsb, program - 1])
        time.sleep(SETTLE)
        start = time.time()
        common = kb.read(drum(args.part), 0x12)
        keys = {note: kb.read(drum_tone(args.part, note), TONE_SIZE) for note in range(21, 109)}
        took = time.time() - start
    finally:
        kb.write(plus(part, 0x04), before)
    missing = [n for n, tone in keys.items() if not tone or None in tone]
    print(f"Kit {text(common[:12]) if common else None!r}: 88 keys read in {took:.1f} s,"
          f" {len(missing)} incomplete {missing or ''}")
    for note, tone in keys.items():
        if tone and None not in tone:
            waves = [tone[w] for w in (0x21, 0x3E, 0x5B, 0x78)]
            print(f"  {note:>3}  {text(tone[:12]):<12}  waves on {waves}  "
                  f"mute group {tone[0x0D]}  one-shot {tone[ONE_SHOT]}")
    out = Path(f"drum-kit-{msb}-{lsb}-{program}-{time.strftime('%Y%m%d-%H%M%S')}.json")
    out.write_text(json.dumps({"common": common, "keys": keys}))
    print(f"Written to {out}. Part {args.part}'s sound put back.")


DUMPS = [(86, 65, 4), (86, 65, 5), (86, 65, 6), (86, 65, 8)]  # 808, 909, EDM 1, Drum&Bs


def cmd_dump(kb, args):
    """Every byte of the gapped kits (or the kits named), read on a part
    nobody plays, for presets that edit them (each byte as the kit has it,
    for Reset)."""
    part = performance_part(args.part)
    before = kb.read(plus(part, 0x04), 3)
    if not before or None in before:
        sys.exit(f"Couldn't read part {args.part}; nothing written.")
    dumps = {}
    kits = [tuple(int(n) for n in kit.split("/")) for kit in args.kits] or DUMPS
    try:
        for msb, lsb, program in kits:
            kb.write(plus(part, 0x04), [msb, lsb, program - 1])
            time.sleep(SETTLE)
            common = kb.read(drum(args.part), 0x12)
            keys = {note: kb.read(drum_tone(args.part, note), TONE_SIZE) for note in range(21, 109)}
            missing = [n for n, tone in keys.items() if not tone or None in tone]
            print(f"  {msb}/{lsb}/{program} {text(common[:12]) if common else None!r}:"
                  f" {len(missing)} keys incomplete {missing or ''}", flush=True)
            dumps[f"{msb}/{lsb}/{program}"] = {"common": common, "keys": keys}
    finally:
        kb.write(plus(part, 0x04), before)
    out = Path(__file__).parent / f"drum-dumps-{time.strftime('%Y%m%d-%H%M%S')}.json"
    out.write_text(json.dumps(dumps))
    print(f"Written to {out}. Part {args.part}'s sound put back.")


TVA_TIMES = to_int([0x00, 0x00, 0x01, 0x3A])  # times 1-4, then levels 1-3
WAVE_L = 0x27  # wave 1's left number, four 4-bit bytes
CHANGES = {
    "pitch": lambda tone: [(0x0F, [tone[0x0F] + 7])],
    "decay": lambda tone: [(TVA_TIMES, [tone[TVA_TIMES], 20, 20, 10, 127, 0, 0])],
    "wave": lambda _: [(WAVE_L, [0, 2, 14, 4])],  # 740 TR909 Kick 1
    "named": lambda _: [(WAVE_L, [0, 2, 15, 9])],  # 761 TR808 Snr 1
}


def cmd_ear(kb, args):
    part = performance_part(1)
    before = kb.read(plus(part, 0x04), 3)
    if not before or None in before:
        sys.exit("Couldn't read part 1; nothing written.")
    played = []
    original = kb._on_message

    def on_message(event, data):
        msg = event[0]
        if msg[0] & 0xF0 == 0x90 and len(msg) > 2 and msg[2] > 0:
            played.append(msg[1])
        original(event, data)

    kb.inp.cancel_callback()
    kb.inp.set_callback(on_message)
    key = tone = None
    try:
        msb, lsb, program = args.pick
        if args.via == "pc":  # as the app picks part 1's sound
            for msg in ([0xB0, 0x00, msb], [0xB0, 0x20, lsb], [0xC0, program - 1]):
                kb.send(msg)
        else:
            kb.write(plus(part, 0x04), [msb, lsb, program - 1])
        time.sleep(SETTLE)
        print("Part 1 has the kit. 5 s to start playing, then 20 s.", flush=True)
        time.sleep(5)
        played.clear()
        for s in range(20):
            if s == 10:
                if not played:
                    print("  10 s  no key played: nothing changed", flush=True)
                else:
                    key = played[-1]
                    tone = kb.read(drum_tone(1, key), TONE_SIZE)
                    if tone and None not in tone:
                        for offset, data in CHANGES[args.change](tone):
                            kb.write(plus(drum_tone(1, key), offset), data)
                        print("  10 s  changed", flush=True)
            time.sleep(1)
    finally:
        if tone and None not in tone:
            kb.write(drum_tone(1, key), tone)
        if args.via == "pc":
            for msg in ([0xB0, 0x00, before[0]], [0xB0, 0x20, before[1]], [0xC0, before[2]]):
                kb.send(msg)
        else:
            kb.write(plus(part, 0x04), before)
        print(f"Keys played: {sorted(set(played))}. Part 1's sound put back.")


# Part tab settings tried on a kit: where (part `10 00 2n xx`, zone
# `10 00 5n xx`), and the value written at 10 s (offsets are +64).
PART_SETTINGS = {
    "cutoff": ("part", 0x11, [0]),          # filter fully closed
    "decay": ("part", 0x21, [0]),           # decay shortest
    "attack": ("part", 0x13, [127]),        # attack slowest
    "release": ("part", 0x14, [127]),       # release longest
    "coarse": ("part", 0x09, [64 + 12]),    # an octave up
    "octave": ("zone", 0x00, [64 + 1]),     # the keys an octave up
    "vibrato": ("part", 0x22, [127, 127]),  # rate and depth full
}


def cmd_part(kb, args):
    kind, offset, value = PART_SETTINGS[args.set]
    base = performance_part(1) if kind == "part" else [0x10, 0x00, 0x50, 0x00]
    where = plus(base, offset)
    part = performance_part(1)
    before = kb.read(plus(part, 0x04), 3)
    was = kb.read(where, len(value))
    if not before or None in before or not was or None in was:
        sys.exit("Couldn't read part 1; nothing written.")
    msb, lsb, program = args.pick
    try:
        for msg in ([0xB0, 0x00, msb], [0xB0, 0x20, lsb], [0xC0, program - 1]):
            kb.send(msg)
        time.sleep(SETTLE)
        print(f"Part 1 has the kit ({args.set} was {was}). 5 s to start, then 20 s.", flush=True)
        time.sleep(5)
        for s in range(20):
            if s == 10:
                kb.write(where, value)
                print(f"  10 s  {args.set} set to {value}", flush=True)
            time.sleep(1)
    finally:
        kb.write(where, was)
        for msg in ([0xB0, 0x00, before[0]], [0xB0, 0x20, before[1]], [0xC0, before[2]]):
            kb.send(msg)
        print(f"{args.set} put back to {was}; part 1's sound put back.")


def cmd_check(kb, args):
    """Silent: pick the 808 Kit on part 1, read back what part 1 holds, put
    its sound back."""
    part = performance_part(1)
    before = kb.read(part, 0x07)
    if not before or None in before:
        sys.exit("Couldn't read part 1; nothing written.")
    print(f"Part 1 before: channel {before[0] + 1}, receive {before[1]}, "
          f"bank {before[4]}/{before[5]}, program {before[6] + 1}; "
          f"patch {text(kb.read([0x11, 0, 0, 0], 12))!r}")
    try:
        kb.write(plus(part, 0x04), [86, 65, 3])
        time.sleep(0.5)
        after = kb.read(part, 0x07)
        print(f"Part 1 after:  bank {after[4]}/{after[5]}, program {after[6] + 1}; "
              f"patch {text(kb.read([0x11, 0, 0, 0], 12))!r}, "
              f"kit {text(kb.read(drum(1), 12))!r}")
        for t in (2, 4, 6, 8, 10, 12):
            time.sleep(2)
            now = kb.read(plus(part, 0x04), 3)
            print(f"  {t:>2} s: bank {now[0]}/{now[1]}, program {now[2] + 1}", flush=True)
        zones = [kb.read([0x10, 0x00, 0x50 + c, 0x00], 0x0E) for c in range(4)]
        for c, zone in enumerate(zones, 1):
            print(f"  zone {c}: {hexs(zone) if zone else None}")
    finally:
        kb.write(plus(part, 0x04), before[4:7])
        print("Part 1's sound put back.")


def cmd_who(kb, args):
    """Read only: every zone and part's sound, then 10 s of notes by channel."""
    for n in range(1, 17):
        zone = kb.read([0x10, 0x00, 0x50 + n - 1, 0x00], 0x0E)
        p = kb.read(performance_part(n), 0x07)
        if zone and p and None not in zone and None not in p:
            print(f"  part {n:>2}: zone {'on ' if zone[1] else 'off'} keys {zone[12]}-{zone[13]}"
                  f"  channel {p[0] + 1}  bank {p[4]}/{p[5]} program {p[6] + 1}", flush=True)
    heard = {}
    original = kb._on_message

    def on_message(event, data):
        msg = event[0]
        if msg[0] & 0xF0 == 0x90 and len(msg) > 2 and msg[2] > 0:
            heard.setdefault(msg[0] & 0x0F, set()).add(msg[1])
        original(event, data)

    kb.inp.cancel_callback()
    kb.inp.set_callback(on_message)
    print("Play now, 10 s.", flush=True)
    time.sleep(10)
    for ch, notes in sorted(heard.items()):
        print(f"  channel {ch + 1}: notes {sorted(notes)}")


KITS = ([(86, 64, pc) for pc in range(1, 20)] + [(86, 65, pc) for pc in range(1, 10)]
        + [(120, 0, pc) for pc in (1, 9, 17, 25, 26, 33, 41, 49, 57)])
NAMED = 861  # waves.tsv names group 1 up to here


def cmd_scan(kb, args):
    """Silent, on part 8: every kit's keys, and which use waves past NAMED."""
    part = performance_part(args.part)
    before = kb.read(plus(part, 0x04), 3)
    if not before or None in before:
        sys.exit(f"Couldn't read part {args.part}; nothing written.")
    ch = args.part - 1
    out = {}
    try:
        for msb, lsb, program in KITS:
            for msg in ([0xB0 | ch, 0x00, msb], [0xB0 | ch, 0x20, lsb], [0xC0 | ch, program - 1]):
                kb.send(msg)
            time.sleep(SETTLE)
            name = text(kb.read(drum(args.part), 12))
            keys, unnamed = {}, []
            for note in range(21, 109):
                tone = kb.read(drum_tone(args.part, note), TONE_SIZE)
                if not tone or None in tone:
                    continue
                waves = [tone[o + 6] << 12 | tone[o + 7] << 8 | tone[o + 8] << 4 | tone[o + 9]
                         for o in (0x21, 0x3E, 0x5B, 0x78) if tone[o]]
                if waves:
                    keys[note] = {"name": text(tone[:12]), "waves": waves}
                    if all(w > NAMED for w in waves):
                        unnamed.append(note)
            out[f"{msb}/{lsb}/{program}"] = {"name": name, "keys": keys}
            print(f"  {msb:>3} {lsb:>3} {program:>3}  {name:<12}  {len(keys):>2} keys,"
                  f" {len(unnamed):>2} only on unnamed waves", flush=True)
    finally:
        msb, lsb, pc = before
        for msg in ([0xB0 | ch, 0x00, msb], [0xB0 | ch, 0x20, lsb], [0xC0 | ch, pc]):
            kb.send(msg)
    path = Path(f"drum-scan-{time.strftime('%Y%m%d-%H%M%S')}.json")
    path.write_text(json.dumps(out, indent=1))
    print(f"Written to {path}. Part {args.part}'s sound put back.")


def main():
    ap = argparse.ArgumentParser(description=__doc__,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", default="GO:KEYS")
    ap.add_argument("--part", type=int, default=8, choices=range(1, 17))
    sub = ap.add_subparsers(dest="command", required=True)
    sub.add_parser("kits", help="which kits exist, by name (nothing to hear)")
    key = sub.add_parser("key", help="read one key of the part's kit")
    key.add_argument("--note", type=int, default=36, choices=range(21, 109))
    kit = sub.add_parser("kit", help="read a whole kit, timed (nothing to hear)")
    kit.add_argument("--pick", type=int, nargs=3, metavar=("MSB", "LSB", "PROGRAM"),
                     default=(86, 65, 4))
    ear = sub.add_parser("ear", help="by ear, 20 s: a played key changed at 10 s, on part 1")
    ear.add_argument("--change", choices=sorted(CHANGES), required=True)
    ear.add_argument("--via", choices=("sysex", "pc"), default="pc")
    ear.add_argument("--pick", type=int, nargs=3, metavar=("MSB", "LSB", "PROGRAM"),
                     default=(86, 65, 4))
    part = sub.add_parser("part", help="by ear, 20 s: a Part tab setting changed on a kit at 10 s")
    part.add_argument("--set", choices=sorted(PART_SETTINGS), required=True)
    part.add_argument("--pick", type=int, nargs=3, metavar=("MSB", "LSB", "PROGRAM"),
                      default=(120, 0, 26))
    sub.add_parser("check", help="silent: the 808 Kit on part 1, read back")
    sub.add_parser("who", help="read only: zones, parts' sounds, notes by channel")
    sub.add_parser("scan", help="silent: every kit's keys and waves, on part 8")
    dump = sub.add_parser("dump", help="silent: every byte of the 808, 909, EDM 1 and Drum&Bs kits"
                          " (or those named, as 120/0/33), on part 8")
    dump.add_argument("kits", nargs="*", metavar="MSB/LSB/PROGRAM")
    args = ap.parse_args()
    kb = Keyboard(args.port)
    {"kits": cmd_kits, "key": cmd_key, "kit": cmd_kit, "ear": cmd_ear, "check": cmd_check, "part": cmd_part, "who": cmd_who, "scan": cmd_scan, "dump": cmd_dump}[args.command](kb, args)


if __name__ == "__main__":
    main()
