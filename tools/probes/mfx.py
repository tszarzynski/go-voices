#!/usr/bin/env python3
"""Probe the GO:KEYS's multi-effects (MFX) over MIDI, using the JUNO-DS's
performance map (JUNO-DS MIDI Implementation, p. 20 onwards).

    python3 tools/probes/mfx.py read              # read only; saves a snapshot
    python3 tools/probes/mfx.py ab --mode patch   # A/B: the sound's own MFX
    python3 tools/probes/mfx.py ab --mode distortion
    python3 tools/probes/mfx.py restore mfx-snapshot-....json

`ab` saves everything it will touch, then every few seconds switches the
part's Output Assign between MFX (0) and direct (A, 1) while you play. It
puts everything back on exit, Ctrl-C included. Snapshots are saved in the
current folder.

Needs python-rtmidi. The keyboard on Bluetooth: "GO:KEYS MIDI Bluetooth".
"""

import argparse
import json
import sys
import threading
import time

import rtmidi

MODEL = [0x00, 0x00, 0x00, 0x3C]  # GO:KEYS
PACE = 0.010  # one message every 10 ms: faster loses SysEx over Bluetooth

MFX_TYPES = (
    "THRU EQUALIZER SPECTRUM ISOLATOR LOW-BOOST SUPER-FILTER STEP-FILTER "
    "ENHANCER AUTO-WAH HUMANIZER SPEAKER-SIM PHASER STEP-PHASER "
    "MLT-STAGE-PHASER INFINITE-PHASER RING-MOD STEP-RING-MOD TREMOLO "
    "AUTO-PAN STEP-PAN SLICER ROTARY VK-ROTARY CHORUS FLANGER STEP-FLANGER "
    "HEXA-CHORUS TREMOLO-CHORUS SPACE-D 3D-CHORUS 3D-FLANGER 3D-STEP-FLANGER "
    "2BAND-CHORUS 2BAND-FLANGER 2BAND-STEP-FLANGER OVERDRIVE DISTORTION "
    "VS-OVERDRIVE VS-DISTORTION GUITAR-AMP-SIM COMPRESSOR LIMITER GATE DELAY "
    "LONG-DELAY SERIAL-DELAY MOD-DELAY 3TAP-PAN-DELAY 4TAP-PAN-DELAY "
    "MULTI-TAP-DELAY REVERSE-DELAY SHUFFLE-DELAY 3D-DELAY ANALOG-DELAY "
    "ANALOG-LONG-DELAY TAPE-ECHO LOFI-NOISE LOFI-COMPRESS LOFI-RADIO "
    "TELEPHONE PHONOGRAPH PITCH-SHIFTER 2VOI-PCH-SHIFTER STEP-PCH-SHIFTER "
    "REVERB GATED-REVERB OD>CHORUS OD>FLANGER OD>DELAY DST>CHORUS "
    "DST>FLANGER DST>DELAY ENH>CHORUS ENH>FLANGER ENH>DELAY CHORUS>DELAY "
    "FLANGER>DELAY CHORUS>FLANGER SYMPATHETIC-RESO VOCODER BIT-CRUSHER"
).split()
assert len(MFX_TYPES) == 81

# --- addresses: 4 bytes of 7 bits -------------------------------------------


def to_int(address):
    value = 0
    for byte in address:
        value = value << 7 | byte
    return value


def to_bytes(value):
    return [value >> shift & 0x7F for shift in (21, 14, 7, 0)]


def plus(address, offset):
    return to_bytes(to_int(address) + offset)


SETUP_MFX = [0x01, 0x00, 0x00, 0x0A]  # MFX1–3 switch, chorus, reverb switch
PERF_SOURCES = [0x10, 0x00, 0x00, 0x30]  # MFX1–3, chorus, reverb source; …37
MFX = {1: [0x10, 0x00, 0x02, 0x00], 2: [0x10, 0x00, 0x08, 0x00], 3: [0x10, 0x00, 0x0A, 0x00]}
MFX_SIZE = 0x11 + 32 * 4  # type … control assigns, then 32 parameters


def part(n):  # Performance Part n
    return [0x10, 0x00, 0x20 + n - 1, 0x00]


def patch_mfx(n):  # part n's temporary patch, its own MFX block
    return plus([0x11, 0x00, 0x02, 0x00], (n - 1) * to_int([0x00, 0x20, 0x00, 0x00]))


# What `read` reads and `ab` saves: (name, address, size).
def regions(parts):
    out = [
        ("setup MFX1-3/chorus/reverb switch", SETUP_MFX, 5),
        ("perf sources + structure (30-37)", PERF_SOURCES, 8),
    ]
    out += [(f"perf MFX{u}", MFX[u], MFX_SIZE) for u in (1, 2, 3)]
    for n in parts:
        out.append((f"part {n} dry/cho/rev/out assign/MFX sel (1C-20)", plus(part(n), 0x1C), 5))
        out.append((f"part {n} patch MFX", patch_mfx(n), MFX_SIZE))
    return out


# --- Roland SysEx -----------------------------------------------------------


def checksum(data):
    return (128 - sum(data) % 128) & 0x7F


def dt1(address, data):
    body = list(address) + list(data)
    return [0xF0, 0x41, 0x10, *MODEL, 0x12, *body, checksum(body), 0xF7]


def rq1(address, size):
    body = list(address) + to_bytes(size)
    return [0xF0, 0x41, 0x10, *MODEL, 0x11, *body, checksum(body), 0xF7]


class Keyboard:
    def __init__(self, port_hint):
        self.out, self.inp = rtmidi.MidiOut(), rtmidi.MidiIn()
        self.inp.ignore_types(sysex=False)
        index = self._find(self.out.get_ports(), port_hint)
        self.out.open_port(index)
        self.inp.open_port(self._find(self.inp.get_ports(), port_hint))
        self.received = {}  # absolute address -> byte
        self.lock = threading.Lock()
        self.inp.set_callback(self._on_message)

    @staticmethod
    def _find(ports, hint):
        for i, name in enumerate(ports):
            if hint.lower() in name.lower():
                return i
        sys.exit(f"No MIDI port with '{hint}' in its name. Ports: {ports}")

    def _on_message(self, event, _):
        msg = event[0]
        if msg[:3] != [0xF0, 0x41, 0x10] or msg[3:7] != MODEL or msg[7] != 0x12:
            return
        start = to_int(msg[8:12])
        with self.lock:
            for i, byte in enumerate(msg[12:-2]):
                self.received[start + i] = byte

    def send(self, msg):
        self.out.send_message(msg)
        time.sleep(PACE)

    def write(self, address, data):
        self.send(dt1(address, data))

    def read(self, address, size, timeout=1.5):
        start = to_int(address)
        wanted = range(start, start + size)
        with self.lock:
            for a in wanted:
                self.received.pop(a, None)
        self.send(rq1(address, size))
        deadline = time.time() + timeout
        while time.time() < deadline:
            with self.lock:
                if all(a in self.received for a in wanted):
                    return [self.received[a] for a in wanted]
            time.sleep(0.01)
        with self.lock:
            got = [self.received.get(a) for a in wanted]
        n = sum(b is not None for b in got)
        return None if n == 0 else got  # partial: Nones where nothing came


# --- decoding ---------------------------------------------------------------


def hexs(data):
    return " ".join("--" if b is None else f"{b:02X}" for b in data)


def params(block):
    """The 32 parameters, each 4 nibbles, value + 32768."""
    out = []
    for i in range(32):
        nib = block[0x11 + 4 * i : 0x15 + 4 * i]
        if None in nib:
            out.append(None)
            continue
        value = nib[0] << 12 | nib[1] << 8 | nib[2] << 4 | nib[3]
        out.append(value - 32768)
    return out


def describe_mfx(block):
    if block is None:
        return "  no answer"
    t = block[0]
    name = MFX_TYPES[t] if t is not None and t < len(MFX_TYPES) else "?"
    lines = [
        f"  type {t} ({name}), dry/out {block[1]}, chorus send {block[2]}, "
        f"reverb send {block[3]}, output {block[4]}",
        f"  controls (source, sens): {[(block[5 + 2*i], block[6 + 2*i]) for i in range(4)]}, "
        f"assigns {block[0x0D:0x11]}",
    ]
    p = params(block)
    last = max((i for i, v in enumerate(p) if v not in (0, None)), default=-1)
    lines.append(f"  parameters 1-{last + 1}: {p[: last + 1]}")
    return "\n".join(lines)


def describe(name, data):
    if data is None:
        return f"{name}: no answer"
    if len(data) == MFX_SIZE:
        return f"{name}:\n{describe_mfx(data)}"
    text = f"{name}: {hexs(data)}"
    if name.startswith("perf sources"):
        text += "   (0 = PERFORM, n = part n's patch; last = structure type − 1)"
    if "out assign" in name and None not in data:
        assign = {0: "MFX", 1: "A (direct)", 13: "PATCH"}.get(data[3], data[3])
        text += f"   → output {assign}, MFX{data[4] + 1}"
    return text


# --- commands ---------------------------------------------------------------


def snapshot(kb, parts):
    snap = []
    for name, address, size in regions(parts):
        data = kb.read(address, size)
        print(describe(name, data))
        snap.append({"name": name, "address": address, "data": data})
    return snap


def save(snap):
    path = time.strftime("mfx-snapshot-%Y%m%d-%H%M%S.json")
    with open(path, "w") as f:
        json.dump(snap, f, indent=1)
    print(f"\nSaved {path}")
    return path


def restore(kb, snap):
    for entry in snap:
        data = entry["data"]
        if data is None or None in data or "patch MFX" in entry["name"]:
            continue  # nothing whole to put back; patch MFX is never written
        kb.write(entry["address"], data)
    print("Restored.")


def cmd_read(kb, args):
    save(snapshot(kb, range(1, 5)))


def cmd_restore(kb, args):
    with open(args.file) as f:
        restore(kb, json.load(f))


def distortion_block():
    """MFX 36 DISTORTION, laid out as SH Sqr Lead's own read (111, 1, 18, 15,
    64, 34): drive, amp type (0 SMALL … 3 3-STACK), low and high gain
    (−15…+15 dB as 0–30), pan (64 centre), level."""
    block = [36, 127, 0, 0, 0] + [0, 64] * 4 + [0] * 4
    values = [110, 1, 15, 15, 64, 100] + [0] * 26
    for v in values:
        u = (v + 32768) & 0xFFFF
        block += [u >> 12 & 0xF, u >> 8 & 0xF, u >> 4 & 0xF, u & 0xF]
    return block


def cmd_ab(kb, args):
    n, unit = args.part, args.unit
    print(f"Saving what the test touches (part {n}, MFX{unit})…")
    snap = snapshot(kb, [n])
    path = save(snap)
    patch = next(e["data"] for e in snap if e["name"] == f"part {n} patch MFX")
    try:
        # Unit on, its source, its type, the part routed to it.
        kb.write(plus(SETUP_MFX, unit - 1), [1])
        if args.mode == "patch":
            if not patch or patch[0] in (0, None):
                print(f"Part {n}'s sound has no MFX of its own (type {patch and patch[0]}). "
                      "Try another sound, or --mode distortion.")
                return
            print(f"Using the sound's own MFX: {MFX_TYPES[patch[0]]}")
            kb.write(plus(PERF_SOURCES, unit - 1), [n])
        else:
            kb.write(plus(PERF_SOURCES, unit - 1), [0])
            kb.write(MFX[unit], distortion_block())
        if args.toggle == "assign":
            kb.write(plus(part(n), 0x1C), [127])  # dry send
            kb.write(plus(part(n), 0x20), [unit - 1])  # Output MFX Select
        print(f"\nPlay. Every {args.every:g} s: the effect, then none. Ctrl-C to stop.\n")
        end = time.time() + args.seconds
        on = True
        while time.time() < end:
            if args.toggle == "type":  # the unit itself: its effect, or THRU
                kb.write(MFX[unit], distortion_block() if on else [0] + distortion_block()[1:])
            else:  # the part: into the unit, or direct
                kb.write(plus(part(n), 0x1F), [0 if on else 1])
            print("effect" if on else "none  ", flush=True)
            time.sleep(args.every)
            on = not on
        # Check it stuck: read back while routed to the MFX.
        kb.write(plus(part(n), 0x1F), [0])
        print(describe(f"part {n} after", kb.read(plus(part(n), 0x1C), 5)))
        print(describe(f"perf MFX{unit} after", kb.read(MFX[unit], MFX_SIZE)))
    except KeyboardInterrupt:
        print()
    finally:
        restore(kb, snap)
        print(f"(Snapshot kept in {path}; `restore {path}` puts it back again.)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--port", default="GO:KEYS", help="part of the MIDI port name")
    sub = ap.add_subparsers(dest="command", required=True)
    sub.add_parser("read", help="read the MFX state (changes nothing)")
    ab = sub.add_parser("ab", help="A/B a part through an MFX, then restore")
    ab.add_argument("--mode", choices=["patch", "distortion"], default="patch")
    ab.add_argument("--part", type=int, default=1, choices=range(1, 5))
    ab.add_argument("--unit", type=int, default=1, choices=(1, 2, 3))
    ab.add_argument("--toggle", choices=["assign", "type"], default="assign",
                    help="assign: the part's Output Assign (MFX/direct); type: the unit's type (effect/THRU)")
    ab.add_argument("--every", type=float, default=3.0, help="seconds per side")
    ab.add_argument("--seconds", type=float, default=60.0)
    r = sub.add_parser("restore", help="write a saved snapshot back")
    r.add_argument("file")
    args = ap.parse_args()
    kb = Keyboard(args.port)
    {"read": cmd_read, "ab": cmd_ab, "restore": cmd_restore}[args.command](kb, args)


if __name__ == "__main__":
    main()
