#!/usr/bin/env python3
"""Does the GO:KEYS send MIDI clock, so it could lead the Looper without a P-6?

    python3 tools/probes/gokeys_clock.py      # 60 s: what the GO:KEYS sends

Only reads. Start the keyboard's Loop Mix (or rhythm) while it listens,
let it play, then stop it. Prints clock ticks (and the tempo they make),
Start / Continue / Stop, and the notes and controls per channel.

Needs python-rtmidi. Port: "GO:KEYS".
"""

import statistics
import sys
import time
from collections import Counter

import rtmidi

SECONDS = 60


def main():
    port = rtmidi.MidiIn()
    names = port.get_ports()
    index = next((i for i, n in enumerate(names) if "go:keys" in n.lower()), None)
    if index is None:
        sys.exit(f"No GO:KEYS port: {names}")
    port.open_port(index)
    port.ignore_types(sysex=True, timing=False, active_sense=True)

    clocks, transport, kinds = [], [], Counter()

    def on_message(event, _):
        msg, now = event[0], time.perf_counter()
        status = msg[0]
        if status == 0xF8:
            clocks.append(now)
        elif status in (0xFA, 0xFB, 0xFC):
            name = {0xFA: "Start", 0xFB: "Continue", 0xFC: "Stop"}[status]
            transport.append((now, name))
        elif status >= 0x80:
            kind = {0x8: "note off", 0x9: "note on", 0xB: "control", 0xC: "program"}.get(
                status >> 4, f"{status >> 4:X}x"
            )
            kinds[(kind, (status & 0x0F) + 1)] += 1

    port.set_callback(on_message)
    start = time.perf_counter()
    print(f"Listening {SECONDS} s: start Loop Mix on the keyboard, let it play, then stop it.")
    end = time.time() + SECONDS
    while (left := end - time.time()) > 0:
        print(f"\r  {left:4.0f} s left, {len(clocks)} clock ticks ", end="", flush=True)
        time.sleep(0.25)
    print()
    port.close_port()

    print(f"\nClock ticks: {len(clocks)}")
    if len(clocks) > 24:
        gaps = [b - a for a, b in zip(clocks, clocks[1:])]
        tick = statistics.median(gaps)
        jitter = statistics.pstdev(gaps) * 1000
        print(f"  tempo ≈ {60 / (tick * 24):.1f} bpm, tick {tick * 1000:.2f} ms ± {jitter:.2f} ms")
        print(f"  from {clocks[0] - start:.1f} s to {clocks[-1] - start:.1f} s")
    for at, name in transport:
        print(f"{name} at {at - start:.1f} s")
    if not transport:
        print("No Start / Continue / Stop.")
    for (kind, channel), count in sorted(kinds.items(), key=lambda k: (k[0][1], k[0][0])):
        print(f"  channel {channel:2}: {count} {kind}")


if __name__ == "__main__":
    main()
