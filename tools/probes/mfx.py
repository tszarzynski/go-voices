#!/usr/bin/env python3
"""Probe the GO:KEYS's multi-effects (MFX) over MIDI, using the JUNO-DS's
performance map (JUNO-DS MIDI Implementation, p. 20 onwards).

    python3 tools/probes/mfx.py read              # read only; saves a snapshot
    python3 tools/probes/mfx.py ab --mode patch   # A/B: the sound's own MFX
    python3 tools/probes/mfx.py ab --mode distortion
    python3 tools/probes/mfx.py restore mfx-snapshot-....json
    python3 tools/probes/mfx.py pads              # read only: watch MFX3 while pads are held
    python3 tools/probes/mfx.py func              # read only: Func + the pads, closely: touch, slide, let go
    python3 tools/probes/mfx.py sends --unit 1    # which reverb send counts, by ear
    python3 tools/probes/mfx.py scan              # every catalogue sound's own MFX
    python3 tools/probes/mfx.py types 15 16 42     # what MFX 1 loads for each type, then restored
    python3 tools/probes/mfx.py summary mfx-scan-....json --table mfx-table.tsv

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
        self.log = False  # print what the keyboard sends of itself
        self.reading = 0  # reads waiting for their reply: not logged
        self.logged = {}  # (status, first data byte) -> when last printed
        self.inp.set_callback(self._on_message)

    @staticmethod
    def _find(ports, hint):
        for i, name in enumerate(ports):
            if hint.lower() in name.lower():
                return i
        sys.exit(f"No MIDI port with '{hint}' in its name. Ports: {ports}")

    def _on_message(self, event, _):
        msg = event[0]
        if self.log and self._unprompted(msg):
            print(f"  [keyboard sent] {hexs(msg)}", flush=True)
        if msg[:3] != [0xF0, 0x41, 0x10] or msg[3:7] != MODEL or msg[7] != 0x12:
            return
        start = to_int(msg[8:12])
        with self.lock:
            for i, byte in enumerate(msg[12:-2]):
                self.received[start + i] = byte

    def _unprompted(self, msg):
        """Worth printing: not a note, clock or the reply to a read; a held
        pad's stream of bends or controllers at most twice a second."""
        if msg[0] & 0xF0 in (0x80, 0x90) or msg[0] in (0xF8, 0xFE):
            return False
        if msg[0] == 0xF0:
            return self.reading == 0
        key = (msg[0], msg[1] if len(msg) > 1 else None)
        now = time.time()
        if now - self.logged.get(key, 0) < 0.5:
            return False
        self.logged[key] = now
        return True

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
        self.reading += 1
        try:
            self.send(rq1(address, size))
            deadline = time.time() + timeout
            while time.time() < deadline:
                with self.lock:
                    if all(a in self.received for a in wanted):
                        return [self.received[a] for a in wanted]
                time.sleep(0.01)
        finally:
            # A moment for a late reply before logging again.
            time.sleep(0.02)
            self.reading -= 1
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


def cmd_pads(kb, args):
    """Read only, unless --set. Watches the switches, sources and MFX3 (and MFX1 and 2's
    types) while you hold each performance pad, printing what changes."""
    watched = [
        ("setup MFX1-3/chorus/reverb switch", SETUP_MFX, 5),
        ("perf sources + structure", PERF_SOURCES, 8),
        ("perf MFX3", MFX[3], MFX_SIZE),
        ("perf MFX1 type/sends", MFX[1], 5),
        ("perf MFX2 type/sends", MFX[2], 5),
    ]
    snap = None
    if args.set is not None:
        # Writes: whether the pads keep the type set or put their own.
        snap = snapshot(kb, [])
        save(snap)
        kb.write(MFX[3], [args.set])
        kb.write(plus(SETUP_MFX, 2), [1])
        time.sleep(0.3)
        print(f"\nSet MFX3 to type {args.set} ({MFX_TYPES[args.set]}) and switched it on.")
    kb.log = True
    base = {name: kb.read(address, size) for name, address, size in watched}
    for name, data in base.items():
        print(describe(name, data))
    print(f"\nNow hold each pad in turn for a few seconds, then let go. "
          f"Watching for {args.seconds:g} s; Ctrl-C to stop.\n")
    last = dict(base)
    end = time.time() + args.seconds
    try:
        while time.time() < end:
            for name, address, size in watched:
                data = kb.read(address, size)
                if data is None or data == last[name]:
                    continue
                changed = [i for i, (a, b) in enumerate(zip(last[name] or [], data)) if a != b]
                print(f"{time.strftime('%H:%M:%S')} {name}: bytes {[hex(i) for i in changed]} changed")
                print(describe(f"  now {name}", data))
                last[name] = data
            time.sleep(args.every)
    except KeyboardInterrupt:
        print()
    finally:
        if snap is not None:
            kb.log = False
            restore(kb, snap)
    if snap is None:
        print("Done; nothing was written.")


def cmd_func(kb, args):
    """Read only. Follows MFX3's switch, type and third parameter (what Func + the red
    pads write) as fast as the keyboard answers, with everything it sends, notes too."""
    start = time.time()
    seen = {}  # (status, data 1) -> when last printed, for streams

    def stamp():
        return f"{time.time() - start:6.2f}"

    reply = kb._on_message

    def on_message(event, data):
        msg = event[0]
        if msg[0] < 0xF0:
            stream = msg[0] & 0xF0 in (0xB0, 0xE0)
            key = msg[0] if msg[0] & 0xF0 == 0xE0 else (msg[0], msg[1])
            if not stream or time.time() - seen.get(key, 0) > 0.25 or msg[-1] == 0:
                seen[key] = time.time()
                print(f"{stamp()}   sent {hexs(msg)}", flush=True)
        reply(event, data)

    kb.inp.set_callback(on_message)
    last, reads = None, 0
    while time.time() - start < args.seconds:
        switch = kb.read(plus(SETUP_MFX, 2), 1)
        block = kb.read(MFX[3], 0x11 + 3 * 4)
        if switch is None or block is None or None in block:
            continue
        reads += 1
        third = sum(n << s for n, s in zip(block[0x19:0x1D], (12, 8, 4, 0))) - 32768
        now = (switch[0], MFX_TYPES[block[0]], third)
        if now != last:
            print(f"{stamp()} MFX3 {'ON ' if now[0] else 'off'} {now[1]}, third parameter {now[2]}", flush=True)
            last = now
    print(f"Done, {reads} reads; nothing was written.")


# Which slot holds the distortion and which one part 1 goes into, for
# each run: named by number only, so the ear isn't led.
CHAIN_RUNS = {1: (1, 1), 2: (1, 2), 3: (3, 1)}  # run: (distortion in, part into)


def cmd_chain(kb, args):
    """By ear: structure TYPE11 (MFX1 → MFX2 → MFX3), a distortion in one
    unit and THRU in the others, part 1 into one unit; held for --seconds,
    then everything put back."""
    dist, entry = CHAIN_RUNS[args.run]
    snap = snapshot(kb, [1])
    path = save(snap)
    try:
        kb.write(plus(PERF_SOURCES, 7), [10])  # TYPE11
        for unit in (1, 2, 3):
            kb.write(plus(SETUP_MFX, unit - 1), [1])
            kb.write(plus(PERF_SOURCES, unit - 1), [0])  # the performance's
            block = distortion_block()
            kb.write(MFX[unit], block if unit == dist else [0] + block[1:])
        kb.write(plus(part(1), 0x1C), [127])  # dry send
        kb.write(plus(part(1), 0x1F), [0])  # into the effects
        kb.write(plus(part(1), 0x20), [entry - 1])  # which one
        print(describe("structure now", kb.read(plus(PERF_SOURCES, 7), 1)))
        print(f"\nRun {args.run}: play now, {args.seconds:g} s.", flush=True)
        time.sleep(args.seconds)
    except KeyboardInterrupt:
        print()
    finally:
        restore(kb, snap)
        print(f"(Snapshot kept in {path}.)")


def cmd_mute(kb, args):
    """While you play: listens for notes (their channels) for --seconds,
    and halfway sets part --part's level to 0; puts it back at the end."""
    level_at = plus(part(args.part), 0x07)
    before = kb.read(level_at, 1)
    channels = {}

    def on_message(event, _):
        msg = event[0]
        if msg[0] & 0xF0 == 0x90 and msg[2] > 0:
            ch = (msg[0] & 0x0F) + 1
            channels[ch] = channels.get(ch, 0) + 1

    kb.inp.set_callback(on_message)
    print(f"Play now. Part {args.part} silenced in {args.seconds / 2:g} s.", flush=True)
    try:
        time.sleep(args.seconds / 2)
        kb.write(level_at, [0])
        print("Part silenced now.", flush=True)
        time.sleep(args.seconds / 2)
    finally:
        if before and None not in before:
            kb.write(level_at, before)
    print("Notes the keyboard sent, by channel:", channels)


def cmd_listen(kb, args):
    """Read only: prints the controllers and bends the keyboard sends, a
    line each time one moves on to a new value band (or reaches 0 or the
    end), with the time since the start."""
    start = time.time()
    last = {}  # (channel, what) -> last value printed

    def on_message(event, _):
        msg = event[0]
        kind = msg[0] & 0xF0
        channel = (msg[0] & 0x0F) + 1
        if kind == 0xB0:
            what, value = f"CC {msg[1]}", msg[2]
        elif kind == 0xE0:
            what, value = "bend", (msg[2] << 7 | msg[1]) - 8192
        else:
            return
        key = (channel, what)
        before = last.get(key)
        band = 512 if what == "bend" else 16
        ends = value in (0, 127, -8192, 8191)
        if before is None or ends or abs(value - before) >= band:
            last[key] = value
            print(f"{time.time() - start:6.2f} s  ch {channel:2}  {what:6} {value}", flush=True)

    kb.inp.set_callback(on_message)
    print(f"Listening for {args.seconds:g} s …", flush=True)
    time.sleep(args.seconds)
    print("Last values:", {f"ch {c} {w}": v for (c, w), v in sorted(last.items())})


REVERB = [0x10, 0x00, 0x06, 0x00]  # performance reverb: type, level, …
SETUP_REVERB = [0x01, 0x00, 0x00, 0x0E]


def cmd_sends(kb, args):
    """By ear: whether the reverb a part routed through an MFX gets comes
    from the part's own send or the MFX's. Cycles three phases while you
    play short notes; say which ones had reverb. Restores everything."""
    n, unit = args.part, args.unit
    snap = snapshot(kb, [n])
    snap.append({"name": "setup reverb switch", "address": SETUP_REVERB, "data": kb.read(SETUP_REVERB, 1)})
    snap.append({"name": "perf reverb type/level", "address": REVERB, "data": kb.read(REVERB, 2)})
    path = save(snap)
    phases = [
        ("A  the part's reverb send 127, the effect's 0", 127, 0),
        ("B  the part's reverb send 0, the effect's 127", 0, 127),
        ("C  both 0 (no reverb expected)", 0, 0),
    ]
    try:
        kb.write(SETUP_REVERB, [1])
        kb.write(plus(REVERB, 1), [127])  # reverb level up: easy to hear
        kb.write(plus(SETUP_MFX, unit - 1), [1])
        kb.write(plus(PERF_SOURCES, unit - 1), [0])
        block = distortion_block() if args.type == "distortion" else [0] + distortion_block()[1:]
        kb.write(MFX[unit], block)
        kb.write(plus(part(n), 0x1F), [0, unit - 1])  # into the MFX, this unit
        print(f"\nPart {n} through MFX{unit} ({args.type}). Play short notes; "
              f"each phase lasts {args.every:g} s. Ctrl-C to stop.\n")
        if args.phase:
            # One phase, held: easier to judge by ear than a cycle.
            phases = [p for p in phases if p[0].startswith(args.phase)]
        end = time.time() + args.seconds
        while time.time() < end:
            for label, part_send, unit_send in phases:
                kb.write(plus(part(n), 0x1E), [part_send])
                kb.write(plus(MFX[unit], 3), [unit_send])
                print(label, flush=True)
                time.sleep(args.every)
                if time.time() >= end:
                    break
    except KeyboardInterrupt:
        print()
    finally:
        restore(kb, snap)
        print(f"(Snapshot kept in {path}.)")


CATALOGUE = "catalogue/data/patches.tsv"
APP_TYPES = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 26, 28, 29, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 46, 47, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 75, 78, 80}


def cmd_picks(kb, args):
    """Picks sounds on part 1 as the app does (bank select and a program
    change on the channel, one message every 10 ms), optionally asking for
    the sound's settings straight after as the app does with the Layers tab
    open; then reads which sound part 1 has, and counts the picks missed.
    Puts part 1's sound back at the end."""
    import random
    with open(CATALOGUE) as f:
        sounds = [line.rstrip("\n").split("\t") for line in f if line.strip()]
    random.seed(args.seed)
    picks = random.sample(sounds, args.count)
    ch = args.channel - 1
    before = kb.read(plus(part(1), 0x04), 3)
    blocks = [([0x11, 0x00, 0x10, 0x00], 0x29)] + [
        ([0x11, 0x00, 0x20 + 2 * n, 0x00], 154) for n in range(4)
    ] + [([0x11, 0x00, 0x00, 0x00], 0x50)]
    missed = []
    try:
        for i, (name, _, msb, lsb, pc) in enumerate(picks):
            for msg in ([0xB0 | ch, 0, int(msb)], [0xB0 | ch, 32, int(lsb)], [0xC0 | ch, int(pc) - 1]):
                kb.send(msg)
                time.sleep(PACE)
            if args.with_read:
                for address, size in blocks:
                    kb.send(rq1(address, size))
                    time.sleep(PACE)
            time.sleep(args.wait)
            got = kb.read(plus(part(1), 0x04), 3)
            want = [int(msb), int(lsb), int(pc) - 1]
            ok = got == want
            if not ok:
                missed.append((name, want, got))
            print(f"{i + 1:3} {'ok  ' if ok else 'MISS'} {name} {want} got {got}", flush=True)
    except KeyboardInterrupt:
        print()
    finally:
        if before and None not in before:
            kb.write(plus(part(1), 0x04), before)
    print(f"\n{len(missed)} missed of {len(picks)}" + (" (with the reads)" if args.with_read else ""))


def cmd_scan(kb, args):
    """Picks every catalogue sound on a spare part (default 16, which
    plays no keys) and reads the MFX it comes with. Saves them all to
    mfx-scan-*.json, puts the part's sound back, then summarises."""
    with open(args.catalogue) as f:
        sounds = [line.rstrip("\n").split("\t") for line in f if line.strip()]
    if args.limit:
        sounds = sounds[: args.limit]
    n = args.part
    before = kb.read(plus(part(n), 0x04), 3)
    print(f"Scanning {len(sounds)} sounds on part {n} (it was {before}); ~{len(sounds) * (args.delay + 0.15) / 60:.0f} min.")
    found = []
    try:
        for i, (name, category, msb, lsb, pc) in enumerate(sounds):
            kb.write(plus(part(n), 0x04), [int(msb), int(lsb), int(pc) - 1])
            time.sleep(args.delay)
            block = kb.read(patch_mfx(n), MFX_SIZE)
            entry = {"name": name, "category": category, "msb": int(msb), "lsb": int(lsb), "pc": int(pc)}
            if block is None or None in block:
                entry["error"] = "no whole answer"
            else:
                entry |= {"type": block[0], "sends": block[1:4], "parameters": params(block)}
            found.append(entry)
            if i % 50 == 0:
                print(f"  {i}/{len(sounds)} {name}: {entry.get('type', entry.get('error'))}", flush=True)
    except KeyboardInterrupt:
        print("\nStopped; saving what was read.")
    finally:
        if before and None not in before:
            kb.write(plus(part(n), 0x04), before)
    path = time.strftime("mfx-scan-%Y%m%d-%H%M%S.json")
    with open(path, "w") as f:
        json.dump(found, f, indent=1)
    print(f"Saved {path}\n")
    summarise(found)


def cmd_types(kb, args):
    """Saves MFX 1's block, sets its type to each one asked for in turn and
    reads the 32 parameters the keyboard loads for it, then writes the
    saved block back and checks it reads back the same. Saves the reads
    to mfx-types-*.json."""
    address = MFX[1]
    before = kb.read(address, MFX_SIZE)
    if before is None or None in before:
        sys.exit("No whole answer for MFX 1: nothing changed.")
    found = {}
    try:
        for number in args.numbers:
            kb.write(address, [number])
            time.sleep(args.delay)
            block = kb.read(address, MFX_SIZE)
            if block is None or None in block or block[0] != number:
                found[number] = None
                print(f"{number:2} {MFX_TYPES[number]}: no whole answer")
                continue
            found[number] = params(block)
            print(f"{number:2} {MFX_TYPES[number]}: {found[number]}", flush=True)
    finally:
        kb.write(address, before)
        time.sleep(args.delay)
        after = kb.read(address, MFX_SIZE)
        if after != before:
            kb.write(plus(address, 0x11), before[0x11:])
            time.sleep(args.delay)
            after = kb.read(address, MFX_SIZE)
        print("Restored MFX 1." if after == before else f"MFX 1 NOT as before: {hexs(after or [])}")
    path = time.strftime("mfx-types-%Y%m%d-%H%M%S.json")
    with open(path, "w") as f:
        json.dump({"before": before, "types": found}, f, indent=1)
    print(f"Saved {path}")


def app_table(path):
    """The app's settings by (type, slot): label and default, from
    `cargo run -q -p shared --example mfx_table`."""
    table = {}
    if path:
        with open(path) as f:
            for line in f:
                number, _, slot, label, default = line.rstrip("\n").split("\t")
                table[(int(number), int(slot))] = (label, int(default))
    return table


def summarise(found, table=None):
    """Per type: how many sounds, and each parameter's range and commonest
    value across them; the app's 12 types in full, the rest counted. With
    the app's table, each slot's label and default beside them, and the
    app's slots the keyboard never set marked."""
    from collections import Counter, defaultdict

    table = table or {}

    by_type = defaultdict(list)
    for entry in found:
        if "type" in entry:
            by_type[entry["type"]].append(entry)
    errors = sum("error" in e for e in found)
    print(f"{len(found)} sounds read, {errors} without a whole answer.")
    for t in sorted(by_type, key=lambda t: (t not in APP_TYPES, t)):
        entries = by_type[t]
        name = MFX_TYPES[t] if t < len(MFX_TYPES) else "?"
        if t not in APP_TYPES:
            print(f"type {t:2} {name}: {len(entries)} sounds")
            continue
        print(f"\ntype {t:2} {name}: {len(entries)} sounds, e.g. {', '.join(e['name'] for e in entries[:4])}")
        for slot in range(32):
            values = [e["parameters"][slot] for e in entries]
            app = table.get((t, slot))
            if all(v == 0 for v in values) and app is None:
                continue
            common, count = Counter(values).most_common(1)[0]
            ours = f"   app: {app[0]}, default {app[1]}" if app else ("   app: (none)" if table else "")
            print(f"  slot {slot:2}: {min(values)}..{max(values)}, commonest {common} ({count}/{len(values)}){ours}")


def cmd_summary(kb, args):
    with open(args.file) as f:
        summarise(json.load(f), app_table(args.table))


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
    pads = sub.add_parser("pads", help="read only: watch MFX3 while you hold each pad")
    pads.add_argument("--seconds", type=float, default=120.0)
    pads.add_argument("--every", type=float, default=0.3, help="seconds between reads")
    pads.add_argument("--set", type=int, help="first set MFX3 to this type and switch it on (restored after)")
    func = sub.add_parser("func", help="read only: follow what Func + the pads do to MFX3")
    func.add_argument("--seconds", type=float, default=40.0)
    picks = sub.add_parser("picks", help="pick sounds on part 1 as the app does; count those the keyboard missed")
    picks.add_argument("--count", type=int, default=30)
    picks.add_argument("--wait", type=float, default=0.3, help="seconds before reading what part 1 has")
    picks.add_argument("--channel", type=int, default=1)
    picks.add_argument("--with-read", action="store_true", help="ask for the sound's settings straight after, as the Layers tab does")
    picks.add_argument("--seed", type=int, default=1)
    chain = sub.add_parser("chain", help="by ear: effects in a row (TYPE11), part 1 into one of them")
    chain.add_argument("--run", type=int, choices=sorted(CHAIN_RUNS), required=True)
    chain.add_argument("--seconds", type=float, default=20.0)
    mute = sub.add_parser("mute", help="by ear: a part silenced halfway while you play; logs the notes' channels")
    mute.add_argument("--part", type=int, default=1)
    mute.add_argument("--seconds", type=float, default=20.0)
    listen = sub.add_parser("listen", help="read only: print the controllers and bends the keyboard sends")
    listen.add_argument("--seconds", type=float, default=20.0)
    sends = sub.add_parser("sends", help="by ear: which reverb send counts for a part through an MFX")
    sends.add_argument("--part", type=int, default=1, choices=range(1, 5))
    sends.add_argument("--unit", type=int, default=1, choices=(1, 2, 3))
    sends.add_argument("--type", choices=["distortion", "thru"], default="distortion")
    sends.add_argument("--every", type=float, default=4.0, help="seconds per phase")
    sends.add_argument("--seconds", type=float, default=72.0)
    sends.add_argument("--phase", choices=["A", "B", "C"], help="hold just this phase for --seconds")
    scan = sub.add_parser("scan", help="read every catalogue sound's own MFX on a spare part")
    scan.add_argument("--part", type=int, default=16, choices=range(1, 17))
    scan.add_argument("--delay", type=float, default=0.25, help="seconds for a sound to load")
    scan.add_argument("--limit", type=int, default=0, help="only the first N sounds (0: all)")
    scan.add_argument("--catalogue", default=CATALOGUE)
    types = sub.add_parser("types", help="what MFX 1 loads for each type number, then restored")
    types.add_argument("numbers", type=int, nargs="+", choices=range(1, 81), metavar="N")
    types.add_argument("--delay", type=float, default=0.5, help="seconds for a type to load")
    summary = sub.add_parser("summary", help="summarise a saved scan (no keyboard needed)")
    summary.add_argument("file")
    summary.add_argument("--table", help="the app's table: cargo run -q -p shared --example mfx_table > t.tsv")
    args = ap.parse_args()
    if args.command == "summary":
        cmd_summary(None, args)
        return
    kb = Keyboard(args.port)
    commands = {"read": cmd_read, "ab": cmd_ab, "restore": cmd_restore, "pads": cmd_pads, "func": cmd_func,
                "listen": cmd_listen, "chain": cmd_chain, "picks": cmd_picks, "mute": cmd_mute,
                "sends": cmd_sends, "scan": cmd_scan, "types": cmd_types}
    commands[args.command](kb, args)


if __name__ == "__main__":
    main()
