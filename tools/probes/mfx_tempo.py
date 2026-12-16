#!/usr/bin/env python3
"""What tempo does an MFX note value follow?

    mfx_tempo.py read          # panel tempo, performance tempo, MFX1's type
    mfx_tempo.py set T         # both tempos to T, nothing else
    mfx_tempo.py reinit T      # both tempos to T, then MFX1 rewritten as it is
    mfx_tempo.py perf T        # the performance tempo only
    mfx_tempo.py panel T       # the panel tempo only
    mfx_tempo.py ab A B        # MFX1's two delay times flip A, B every 4 s
                               # for 24 s; each note:INDEX or ms:VALUE

Heard 16 Dec 2026 (go-keys-midi.md): note values play at a fixed 120.

The first run saves a snapshot (mfx-tempo-snapshot.json, in the current folder); `restore`
writes its tempos and MFX1 block back.
"""

import json
import os
import sys
import threading
import time

import rtmidi

GOKEYS = [0, 0, 0, 0x3C]
PANEL = [0, 0, 0, 0x28]
PANEL_TEMPO = [1, 0, 1, 8]
UP, DOWN = [1, 0, 5, 4], [1, 0, 5, 3]
PERF_TEMPO = [0x10, 0, 0x60, 0x54]
MFX1 = [0x10, 0, 2, 0]
MFX_SIZE = 0x11 + 32 * 4
SNAPSHOT = "mfx-tempo-snapshot.json"  # in the current folder


def to_int(a):
    v = 0
    for b in a:
        v = v << 7 | b
    return v


def to_bytes(v):
    return [v >> s & 0x7F for s in (21, 14, 7, 0)]


def checksum(body):
    return (128 - sum(body) % 128) % 128


def sysex(model, command, body):
    return [0xF0, 0x41, 0x10, *model, command, *body, checksum(body), 0xF7]


def port(kind):
    p = kind()
    i = next((i for i, n in enumerate(p.get_ports()) if "go:keys" in n.lower()), None)
    if i is None:
        sys.exit(f"No GO:KEYS port: {p.get_ports()}")
    p.open_port(i)
    return p


out, inp = port(rtmidi.MidiOut), port(rtmidi.MidiIn)
inp.ignore_types(sysex=False, timing=True, active_sense=True)
received, lock = {}, threading.Lock()


def on_message(event, _):
    m = event[0]
    if m[:3] != [0xF0, 0x41, 0x10] or m[7] != 0x12:
        return
    model, start = tuple(m[3:7]), to_int(m[8:12])
    with lock:
        for i, b in enumerate(m[12:-2]):
            received[(model, start + i)] = b


inp.set_callback(on_message)


def send(m):
    out.send_message(m)
    time.sleep(0.01)


def read(model, address, size):
    start = to_int(address)
    keys = [(tuple(model), start + i) for i in range(size)]
    with lock:
        for k in keys:
            received.pop(k, None)
    send(sysex(model, 0x11, address + to_bytes(size)))
    deadline = time.time() + 3
    while time.time() < deadline:
        with lock:
            if all(k in received for k in keys):
                return [received[k] for k in keys]
        time.sleep(0.01)
    sys.exit(f"No answer at {address}")


def panel_tempo():
    hi, lo = read(PANEL, PANEL_TEMPO, 2)
    return hi << 7 | lo


def perf_tempo():
    hi, lo = read(GOKEYS, PERF_TEMPO, 2)
    return hi << 4 | lo


def set_perf(t):
    send(sysex(GOKEYS, 0x12, PERF_TEMPO + [t >> 4, t & 15]))


def set_panel(t):
    for _ in range(4):
        diff = t - panel_tempo()
        if diff == 0:
            return
        for _ in range(abs(diff)):
            send(sysex(PANEL, 0x12, (UP if diff > 0 else DOWN) + [0]))
            time.sleep(0.03)
        time.sleep(0.2)
    print("panel tempo didn't settle")


def mfx1():
    return read(GOKEYS, MFX1, MFX_SIZE)


def rewrite(block):
    # Type first (it loads the type's defaults), then the rest as it was.
    send(sysex(GOKEYS, 0x12, MFX1 + block[:1]))
    time.sleep(0.1)
    send(sysex(GOKEYS, 0x12, to_bytes(to_int(MFX1) + 1) + block[1:]))


def show(label):
    block = mfx1()
    print(f"{label}: panel {panel_tempo()}, performance {perf_tempo()}, MFX1 type {block[0]}")
    return block


def snapshot():
    if os.path.exists(SNAPSHOT):
        return
    block = mfx1()
    with open(SNAPSHOT, "w") as f:
        json.dump({"panel": panel_tempo(), "perf": perf_tempo(), "mfx1": block}, f)
    print(f"saved {SNAPSHOT}")


def parameter(index, value):
    value += 32768
    address = to_bytes(to_int(MFX1) + 0x11 + 4 * index)
    send(sysex(GOKEYS, 0x12, address + [value >> s & 15 for s in (12, 8, 4, 0)]))


def delay_times(spec):
    """Both times of DELAY (left 0-2, right 3-5: switch, ms, note)."""
    kind, value = spec.split(":")
    for base in (0, 3):
        if kind == "note":
            parameter(base, 1)
            parameter(base + 2, int(value))
        else:
            parameter(base, 0)
            parameter(base + 1, int(value))


cmd = sys.argv[1] if len(sys.argv) > 1 else "read"
if cmd == "ab":
    a, b = sys.argv[2:4]
    for i in range(6):
        delay_times((a, b)[i % 2])
        print(f"{'AB'[i % 2]} {(a, b)[i % 2]}", flush=True)
        time.sleep(4)
    delay_times(a)
    sys.exit(f"left at {a}")
t = int(sys.argv[2]) if len(sys.argv) > 2 else None
if cmd == "restore":
    s = json.load(open(SNAPSHOT))
    set_perf(s["perf"])
    set_panel(s["panel"])
    rewrite(s["mfx1"])
    show("restored")
    sys.exit()
snapshot()
show("before")
if cmd in ("set", "reinit", "perf"):
    set_perf(t)
if cmd in ("set", "reinit", "panel"):
    set_panel(t)
if cmd == "reinit":
    time.sleep(0.2)
    rewrite(mfx1())
if cmd != "read":
    time.sleep(0.2)
    show("after")
