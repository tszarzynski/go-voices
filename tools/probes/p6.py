#!/usr/bin/env python3
"""Check what a Roland P-6 on USB gives a looper that plays the GO:KEYS.

    python3 tools/probes/p6.py listen   # 20 s: what the P-6 sends while it plays
    python3 tools/probes/p6.py mute     # 20 s: CC 7 on channel 4, 0 then back up
    python3 tools/probes/p6.py thru     # 20 s: the P-6's channel 4 played on the GO:KEYS

`listen` only reads. `mute` sends CC 7 = 0 on the granular channel for 10 s,
then CC 7 = --level. `thru` sends the P-6's channel 4 notes to GO:KEYS part
--part over Bluetooth (with --mute, the granular engine silenced meanwhile),
and lets every held note go at the end.

Needs python-rtmidi. Ports: "P-6" and "GO:KEYS".
"""

import argparse
import statistics
import sys
import time
from collections import Counter

import rtmidi

GRANULAR = 3  # channel 4, the P-6's G.CH by default
SECONDS = 20


def open_port(cls, hint):
    port = cls()
    for i, name in enumerate(port.get_ports()):
        if hint.lower() in name.lower():
            port.open_port(i)
            return port
    sys.exit(f"No MIDI port with '{hint}' in its name: {port.get_ports()}")


def countdown(seconds):
    end = time.time() + seconds
    while (left := end - time.time()) > 0:
        print(f"\r  {left:4.0f} s left ", end="", flush=True)
        time.sleep(min(left, 0.25))
    print("\r" + " " * 20 + "\r", end="")


def listen(_args):
    p6 = open_port(rtmidi.MidiIn, "P-6")
    p6.ignore_types(sysex=False, timing=False, active_sense=True)
    clocks, events, kinds = [], [], Counter()
    velocities, notes, controls = {}, {}, {}

    def on_message(event, _):
        msg, now = event[0], time.perf_counter()
        status = msg[0]
        if status == 0xF8:
            clocks.append(now)
        elif status in (0xFA, 0xFB, 0xFC):
            name = {0xFA: "Start", 0xFB: "Continue", 0xFC: "Stop"}[status]
            events.append((now, name))
            kinds[name] += 1
        else:
            kind, channel = status & 0xF0, (status & 0x0F) + 1
            name = {0x90: "note on", 0x80: "note off", 0xB0: "CC", 0xE0: "bend"}.get(kind)
            if kind == 0x90 and msg[2] == 0:
                name = "note off"
            if name is None:
                name = f"{status:02X}"
            label = f"ch {channel:2} {name}" + (f" {msg[1]}" if kind == 0xB0 else "")
            kinds[label] += 1
            if name == "note on":
                velocities.setdefault(channel, set()).add(msg[2])
                notes.setdefault(channel, set()).add(msg[1])
            if kind == 0xB0:
                controls.setdefault((channel, msg[1]), []).append(msg[2])
            if len(events) < 40 and kind in (0x90, 0x80):
                events.append((now, f"ch {channel} {name} {msg[1]} vel {msg[2]}"))

    p6.set_callback(on_message)
    countdown(SECONDS)
    p6.close_port()

    print("Clock:", end=" ")
    if len(clocks) > 24:
        gaps = [b - a for a, b in zip(clocks, clocks[1:])]
        mean = statistics.mean(gaps)
        print(f"{len(clocks)} ticks, {60 / (mean * 24):.1f} bpm, "
              f"jitter (sd) {statistics.pstdev(gaps) * 1000:.2f} ms")
    else:
        print(f"{len(clocks)} ticks (none or too few)")
    print("Transport and first notes:")
    start = events[0][0] if events else 0
    for when, what in sorted(events)[:30]:
        print(f"  {when - start:7.3f} s  {what}")
    print("Counts:")
    for label, n in sorted(kinds.items()):
        print(f"  {label:20} {n}")
    for channel in sorted(notes):
        print(f"ch {channel}: notes {sorted(notes[channel])}, velocities {sorted(velocities[channel])}")
    for (channel, number), values in sorted(controls.items()):
        print(f"ch {channel} CC {number}: {len(values)} values, {min(values)}-{max(values)}, "
              f"first {values[0]}, last {values[-1]}")


def cc7(out, value):
    out.send_message([0xB0 | GRANULAR, 7, value])


def mute(args):
    p6 = open_port(rtmidi.MidiOut, "P-6")
    try:
        cc7(p6, 0)
        print("CC 7 = 0 sent on channel 4.")
        countdown(SECONDS / 2)
    finally:
        cc7(p6, args.level)
        print(f"CC 7 = {args.level} sent on channel 4.")
    countdown(SECONDS / 2)


def thru(args):
    p6_in = open_port(rtmidi.MidiIn, "P-6")
    keys = open_port(rtmidi.MidiOut, "GO:KEYS")
    p6_out = open_port(rtmidi.MidiOut, "P-6") if args.mute else None
    channel, held, sent = args.part - 1, set(), Counter()

    def on_message(event, _):
        msg = event[0]
        kind = msg[0] & 0xF0
        if msg[0] & 0x0F != GRANULAR or kind not in (0x80, 0x90):
            return
        keys.send_message([kind | channel, msg[1], msg[2]])
        if kind == 0x90 and msg[2]:
            held.add(msg[1])
            sent["notes"] += 1
        else:
            held.discard(msg[1])

    try:
        if p6_out:
            cc7(p6_out, 0)
        p6_in.set_callback(on_message)
        countdown(SECONDS)
    finally:
        p6_in.close_port()
        for note in list(held):
            keys.send_message([0x80 | channel, note, 0])
        if p6_out:
            cc7(p6_out, args.level)
    print(f"{sent['notes']} notes sent to part {args.part}.")


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("listen")
    for name in ("mute", "thru"):
        p = sub.add_parser(name)
        p.add_argument("--level", type=int, default=100, help="CC 7 afterwards")
    sub.choices["thru"].add_argument("--part", type=int, default=1, choices=range(1, 8))
    sub.choices["thru"].add_argument("--mute", action="store_true")
    args = parser.parse_args()
    {"listen": listen, "mute": mute, "thru": thru}[args.command](args)


if __name__ == "__main__":
    main()
