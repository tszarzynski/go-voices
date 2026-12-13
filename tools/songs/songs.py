#!/usr/bin/env python3
"""The app's song presets: sounds and Looper clips, written from step grids.

Each song below is the source: its parts are copied from presets already in
`shared/data/classics.json` (format 2) with a few settings changed, and its
clips are written as step grids (16 steps a bar, 24 ticks a beat). Running
this writes each song into `classics.json` by its id, in the layout the
kits' tool keeps, and checks every drum note against the keys that sound on
the GO:KEYS (`tools/probes/drum-scan-*.json` and the repaired kits).

    python3 tools/songs/songs.py

Research and what's been heard: `docs/notes/plans/classic-sounds.md`,
"Song presets".
"""

import copy
import importlib.util
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLASSICS = ROOT / "shared/data/classics.json"
SCAN = ROOT / "tools/probes/drum-scan-20261205-193340.json"

BEAT = 24
STEP = BEAT // 4
BAR = BEAT * 4
NAMED = 861  # the last wave of group 1 the GO:KEYS has (tools/kits/repair.py)

# Keys given a wave the GO:KEYS has, beyond the scan (tools/kits/repair.py).
REPAIRED = {
    "86.65.5": set(range(33, 52)),  # 909 Kit Rebuilt
    "86.65.8": {36, 40},  # Drum&Bs Kit Whole
}


def kits_tool():
    spec = importlib.util.spec_from_file_location("repair", ROOT / "tools/kits/repair.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sounding(kit):
    """The keys of a kit that sound on the GO:KEYS."""
    keys = json.loads(SCAN.read_text())[kit.replace(".", "/")]["keys"]
    whole = {int(key) for key, tone in keys.items() if all(w <= NAMED for w in tone["waves"])}
    return whole | REPAIRED.get(kit, set())


# Clips ---------------------------------------------------------------------

VELOCITY = {"X": 120, "x": 100, "o": 80, "g": 50, "q": 35}


def steps(pattern):
    """A grid's hits: (step, velocity). Bars may be split by '|' or spaces."""
    cells = [c for c in pattern if c not in "| "]
    return [(i, VELOCITY[c]) for i, c in enumerate(cells) if c != "."]


def drums(**lines):
    """Notes from drum lines: name=(key, grid), each hit `length` ticks."""
    notes = []
    for key, pattern in lines.values():
        notes += [(step, [key], 1, velocity) for step, velocity in steps(pattern)]
    return notes


def clip(name, bars, notes, swing=0, length_ticks=None):
    """A clip from (step, [notes], length in steps, velocity) hits.

    `swing` delays every second 16th by that many ticks. A note's off goes
    no later than the clip's last tick, so it never wraps.
    """
    end = bars * BAR
    events = []
    for step, pitches, length, velocity in notes:
        on = step * STEP + (swing if step % 2 else 0)
        off = on + (length_ticks if length_ticks else length * STEP) - 1
        off = min(off, end - 1)
        assert 0 <= on < end, f"{name}: step {step} outside {bars} bars"
        for pitch in pitches:
            events.append((on, pitch, velocity))
            events.append((off, pitch, 0))
    # As the looper keeps them: by tick, offs before ons, else in order.
    events.sort(key=lambda e: (e[0], e[2] > 0))
    return {"name": name, "bars": bars, "notes": [list(e) for e in events]}


def chords(hits):
    """Hits from (bar, step, notes, length in steps, velocity)."""
    return [(bar * 16 + step, notes, length, velocity) for bar, step, notes, length, velocity in hits]


EMPTY = {"bars": 1, "notes": []}


# Parts ---------------------------------------------------------------------


def part(presets, preset, index=0, *, keys=False, **settings):
    """A part copied from one of the app's presets, settings changed by name
    (`reverb_send` for `reverb-send`). Off the keys unless `keys`."""
    copied = copy.deepcopy(presets[preset]["setup"]["parts"][index])
    copied["midi_only"] = not keys
    copied["low"], copied["high"] = 0, 127
    for name, value in settings.items():
        name = name.replace("_", "-")
        found = [v for v in copied["values"] if v["setting"] == name]
        assert found, f"{preset}: no {name}"
        found[0]["value"] = value
    return copied


def keyboard(presets, preset, tempo):
    kept = copy.deepcopy(presets[preset]["setup"]["keyboard"])
    [found] = [v for v in kept if v["setting"] == "tempo"]
    found["value"] = tempo
    return kept


NONE = 2  # a part's Effect: 0 Effect 1, 1 Effect 2, 2 None


# The songs -----------------------------------------------------------------


def good_life(presets):
    """After Inner City, "Good Life" (1988): 121 bpm, B minor.

    Bass: Ableton's Learning Music "Good Life" lesson, its two bars as
    given (D major lanes from D2, the B row its root). Chords: Hooktheory,
    Bm–F#m–Am–Em, a bar each, played as one minor chord moved in parallel
    as Saunderson's sampled chord was. Drums: the usual 909 groove of the
    tutorials (no transcription exists), a little swing.
    """
    B, Cs, Fs, G = 47, 49, 42, 43
    bass = [(0, [Fs]), (3, [Fs]), (6, [Fs]), (9, [B]), (12, [B]), (15, [G]),
            (17, [G]), (19, [G]), (22, [Cs]), (25, [Cs]), (27, [Cs]), (28, [Fs]), (30, [Fs])]
    minor = lambda root: [root, root + 3, root + 7]  # noqa: E731
    roots = [59, 54, 57, 52]  # B3, F#3, A3, E3
    # The stab's rhythm isn't written down anywhere found: three to pick
    # between by ear, each in a scene of its own ("Full" plays A).
    # (step, which chord: 0 this bar's, 1 the next's, length, velocity)
    rhythms = {
        "A": [(0, 0, 2, 110), (3, 0, 1, 95), (6, 0, 2, 100), (10, 0, 1, 95), (12, 0, 2, 105)],
        "B": [(2, 0, 1, 105), (6, 0, 1, 95), (10, 0, 1, 105), (14, 0, 1, 95)],
        "C": [(0, 0, 3, 110), (6, 0, 1, 95), (8, 0, 2, 100), (14, 1, 2, 110)],
    }
    stabs = {
        name: [(bar, step, minor(roots[(bar + which) % 4]), length, velocity)
               for bar in range(4) for step, which, length, velocity in rhythm]
        for name, rhythm in rhythms.items()
    }
    pads = [[62, 66, 71], [61, 66, 69], [60, 64, 69], [59, 64, 67]]  # Bm, F#m, Am, Em
    strings = [(bar, 0, notes, 16, 70) for bar, notes in enumerate(pads)]
    kick, clap, snare, closed, opened = 36, 39, 38, 42, 46
    hats = "xgxg" * 4
    beat = clip("Beat", 1, drums(
        kick=(kick, "x...x...x...x..."), clap=(clap, "....x.......x..."),
        snare=(snare, "....g.......g..."), closed=(closed, "xg.gxg.gxg.gxg.g"),
        opened=(opened, "..o...o...o...o.")), swing=2)
    intro = clip("Kick and hats", 1, drums(
        kick=(kick, "x...x...x...x..."), closed=(closed, hats)), swing=2)
    lift = clip("No kick", 1, drums(
        clap=(clap, "....x.......x..."), closed=(closed, "xg.gxg.gxg.gxg.g"),
        opened=(opened, "..o...o...o...o.")), swing=2)
    return {
        "id": "good-life-song",
        "name": "Good Life Song",
        "setup": {
            "parts": [
                part(presets, "909-kit-rebuilt", effect=NONE, reverb_send=20),
                part(presets, "good-life-bass", effect=NONE),
                part(presets, "good-life-stab-a", keys=True),
                part(presets, "good-life", 1, effect=NONE, level=60, attack=20, release=10),
            ],
            "keyboard": keyboard(presets, "good-life-stab-a", 121),
            "song": {
                "quantise": 0,
                "scenes": ["Intro", "Bass", "Stab", "Full", "Breakdown", "Back in",
                           "Full, stab B", "Full, stab C"],
                "tracks": [
                    {"muted": False, "from_keys": False, "length": 0,
                     "clips": [intro, beat, beat, beat, EMPTY, lift, beat, beat]},
                    {"muted": False, "from_keys": False, "length": 0,
                     "clips": [EMPTY, clip("Bass", 2, [(s, n, 1, 105) for s, n in bass], length_ticks=5),
                               "same", "same", EMPTY, "same", "same", "same"]},
                    {"muted": False, "from_keys": False, "length": 0,
                     "clips": [EMPTY, EMPTY, clip("Stab A", 4, chords(stabs["A"])), "same", "same", "same",
                               clip("Stab B", 4, chords(stabs["B"])),
                               clip("Stab C", 4, chords(stabs["C"]))]},
                    {"muted": False, "from_keys": False, "length": 0,
                     "clips": [EMPTY, EMPTY, EMPTY, clip("Strings", 4, chords(strings)), "same", "same",
                               "same", "same"]},
                ],
            },
        },
    }


def gypsy_woman(presets):
    """After Crystal Waters, "Gypsy Woman (She's Homeless)" (1991): 120 bpm,
    D minor.

    Organ: Bruno Ruviaro's transcription of the intro (sccode.org/1-5gF,
    matching Hooktheory's chords), its voicings an octave down as it plays
    them: a beat, then four dotted eighths, the bar's first chord twice and
    its second three times, the first two half held, the rest short. The
    piano doubles it, as the record's M1 piano and organ. Bass: the chords'
    roots in the same rhythm. Strings: each bar's first chord, held. Drums:
    the tutorials' 90s house groove (no transcription exists), swung.
    """
    am7 = [45, 57, 67, 72, 76]
    bbmaj7 = [46, 58, 69, 74, 77]
    gm7 = [43, 55, 67, 70, 74, 77]
    c7b9 = [48, 60, 67, 70, 73, 76]
    dm9 = [50, 62, 65, 69, 72, 76]
    dm7 = [50, 62, 65, 69, 72, 74]
    em7 = [52, 64, 76, 79, 83, 86]
    ebmaj7 = [51, 63, 75, 79, 82, 86]
    bars = [(am7, bbmaj7), (gm7, c7b9), (dm9, dm7), (dm9, dm7),
            (am7, bbmaj7), (em7, ebmaj7), (dm9, dm7), (dm9, dm7)]
    down = lambda notes: [n - 12 for n in notes]  # noqa: E731
    # (step, which chord, length in ticks, velocity)
    rhythm = [(0, 0, 12, 105), (4, 0, 9, 95), (7, 1, 5, 100), (10, 1, 5, 95), (13, 1, 5, 100)]
    organ = [(bar * 16 + step, down(pair[which]), ticks, velocity)
             for bar, pair in enumerate(bars) for step, which, ticks, velocity in rhythm]
    organ_clip = clip_ticks("Organ", 8, organ)
    piano_clip = clip_ticks("Piano", 8, [(s, n[1:], t, v - 20) for s, n, t, v in organ])
    bass = [(s, [n[0]], t, v) for s, n, t, v in organ]
    bass_clip = clip_ticks("Bass", 8, bass)
    strings = [(bar, 0, down(pair[0])[-3:], 16, 65) for bar, pair in enumerate(bars)]
    kick, clap, snare, closed, opened, shaker = 36, 39, 38, 42, 46, 82
    groove = dict(
        kick=(kick, "x...x...x...x... x...x...x...x..."),
        clap=(clap, "....x.......x... ....x.......x..."),
        snare=(snare, "................ ...............g"),
        closed=(closed, ".g.g.g.g.g.g.g.g .g.g.g.g.g.g.g.g"),
        opened=(opened, "..o...o...o...o. ..o...o...o...o."),
        shaker=(shaker, "qgqgqgqgqgqgqgqg qgqgqgqgqgqgqgqg"),
    )
    beat = clip("Beat", 2, drums(**groove), swing=3)
    intro = clip("Kick and hats", 2, drums(
        kick=groove["kick"], closed=groove["closed"], shaker=groove["shaker"]), swing=3)
    break_ = clip("Shaker", 2, drums(
        opened=groove["opened"], shaker=groove["shaker"]), swing=3)
    track = lambda clips: {"muted": False, "from_keys": False, "length": 0, "clips": clips}  # noqa: E731
    return {
        "id": "gypsy-woman-song",
        "name": "Gypsy Woman Song",
        "setup": {
            "parts": [
                part(presets, "909-kit-rebuilt", effect=NONE, reverb_send=25),
                part(presets, "fm-deep-bass", effect=NONE),
                part(presets, "gypsy-house-organ", 0, keys=True),
                part(presets, "gypsy-house-organ", 1, level=55),
                part(presets, "solina-strings", effect=NONE, level=55),
            ],
            "keyboard": keyboard(presets, "gypsy-house-organ", 120),
            "song": {
                "quantise": 0,
                "scenes": ["Intro", "Bass", "Organ", "Full", "Breakdown"],
                "tracks": [
                    track([intro, beat, beat, beat, break_]),
                    track([EMPTY, bass_clip, "same", "same"]),
                    track([EMPTY, EMPTY, organ_clip, "same", "same"]),
                    track([EMPTY, EMPTY, piano_clip, "same"]),
                    track([EMPTY, EMPTY, EMPTY, clip("Strings", 8, chords(strings)), "same"]),
                ],
            },
        },
    }


def amen_roller(presets):
    """An original: a liquid drum and bass roller, 172 bpm, F minor.

    Drums: the Amen break's well-known shape programmed on the Drum&Bs Kit
    (Ethan Hein's and MusicRadar's step charts): kicks on 1 and 3 and a
    double kick before the second snare, ghost snares on 8, 10 and 16, the
    last bars' snare pushed to 15. Chords: Fm9–Dbmaj9–Eb6/9–Cm9, two bars
    each, on a Rhodes (stabbed) over a string pad; a Reese bass on the
    roots.
    """
    fm9 = [53, 56, 60, 63, 67]
    dbmaj9 = [49, 53, 56, 60, 63]
    eb69 = [51, 55, 58, 60, 65]
    cm9 = [48, 51, 55, 58, 62]
    progression = [fm9, dbmaj9, eb69, cm9]
    roots = [41, 37, 39, 36]  # F2, Db2, Eb2, C2
    keys = [(pair * 2, step, notes, length, velocity)
            for pair, notes in enumerate(progression)
            for step, length, velocity in [(0, 6, 95), (11, 3, 80), (22, 4, 85)]]
    pad = [(pair * 2, 0, notes[1:], 32, 60) for pair, notes in enumerate(progression)]
    bass = [(pair * 32 + step, [root + shift], length, velocity)
            for pair, root in enumerate(roots)
            for step, shift, length, velocity in
            [(0, 0, 8, 110), (10, 0, 4, 100), (14, 12, 2, 90), (16, 0, 6, 105), (26, 0, 4, 100), (30, 7, 2, 90)]]
    kick, snare, ghost, ride, cup, opened, crash = 36, 40, 38, 51, 53, 46, 49
    amen = clip("Amen", 4, drums(
        kick=(kick, "x.x.......xx.... x.x.......xx.... x.x.......x..... ..x.......x....."),
        snare=(snare, "....X.......X... ....X.......X... ....X.........X. ....X.........X."),
        ghost=(ghost, ".......g.g.....o .......g.g.....o .......g.g...... .g.....g.g......"),
        ride=(ride, "o.o.o.o.o.o.o.o. o.o.o.o.o.o.o.o. o.o.o.o.o.o.o.o. o.o.o.o.o...o.o."),
        opened=(opened, "................ ................ ................ ..........o....."),
        crash=(crash, "o............... ................ ................ ................"),
    ))
    roll = clip("Two-step", 2, drums(
        kick=(kick, "x.........x..... x.........x....."),
        snare=(snare, "....X.......X... ....X.......X..."),
        ghost=(ghost, ".......g......g. .....g.g..g....g"),
        ride=(ride, "o.o.o.o.o.o.o.o. o.o.o.o.o.o.o.o."),
        cup=(cup, "..g...g...g...g. ..g...g...g...g."),
    ))
    intro = clip("Ride", 2, drums(
        ride=(ride, "o.o.o.o.o.o.o.o. o.o.o.o.o.o.o.o."),
        ghost=(ghost, ".......q.q.....q .......q.q.....q"),
    ))
    track = lambda clips: {"muted": False, "from_keys": False, "length": 0, "clips": clips}  # noqa: E731
    return {
        "id": "amen-roller",
        "name": "Amen Roller",
        "setup": {
            "parts": [
                part(presets, "drum-and-bs-kit-whole", effect=NONE, reverb_send=15),
                part(presets, "reese-bass", effect=NONE),
                part(presets, "dreamy-rhodes", keys=True),
                part(presets, "solina-strings", effect=NONE, level=50, attack=30),
            ],
            "keyboard": keyboard(presets, "dreamy-rhodes", 172),
            "song": {
                "quantise": 0,
                "scenes": ["Intro", "Keys", "Drop", "Roll", "Breakdown"],
                "tracks": [
                    track([intro, intro, amen, roll]),
                    track([EMPTY, EMPTY, clip("Reese", 8, bass), "same"]),
                    track([EMPTY, clip("Rhodes", 8, chords(keys)), "same", "same", "same"]),
                    track([clip("Pad", 8, chords(pad)), "same", "same", "same", "same"]),
                ],
            },
        },
    }


def clip_ticks(name, bars, notes):
    """A clip from (step, [notes], length in ticks, velocity) hits."""
    end = bars * BAR
    events = []
    for step, pitches, ticks, velocity in notes:
        on = step * STEP
        off = min(on + ticks - 1, end - 1)
        for pitch in pitches:
            events.append((on, pitch, velocity))
            events.append((off, pitch, 0))
    events.sort(key=lambda e: (e[0], e[2] > 0))
    return {"name": name, "bars": bars, "notes": [list(e) for e in events]}


SONGS = [good_life, gypsy_woman, amen_roller]


# Checks and writing --------------------------------------------------------


def settle(song):
    """"same" as the clip before it; no trailing empty slots or names."""
    for track in song["tracks"]:
        clips = []
        for each in track["clips"]:
            clips.append(copy.deepcopy(clips[-1]) if each == "same" else each)
        while clips and clips[-1] == EMPTY:
            clips.pop()
        track["clips"] = clips
    while song["scenes"] and not song["scenes"][-1]:
        song["scenes"].pop()


def check(preset):
    name, setup = preset["name"], preset["setup"]
    song = setup["song"]
    assert len(song["tracks"]) <= len(setup["parts"]), f"{name}: a track without a part"
    for index, track in enumerate(song["tracks"]):
        sound = setup["parts"][index]["sound"]
        keys = sounding(sound) if sound.startswith(("86.", "120.")) else None
        for each in track["clips"]:
            end = each["bars"] * BAR
            assert 1 <= each["bars"] <= 8, f"{name}: {each['bars']} bars"
            for tick, note, velocity in each["notes"]:
                assert 0 <= tick < end and 0 <= note <= 127 and 0 <= velocity <= 127, (name, tick, note)
                if keys is not None and velocity:
                    assert note in keys, f"{name}: key {note} is silent on {sound}"


def main():
    layout = kits_tool().layout
    text = CLASSICS.read_text()
    classics = json.loads(text)
    assert classics["format"] == "2", "classics.json isn't format 2"
    assert layout(classics) + "\n" == text, "classics.json isn't in the tool's layout"
    presets = {p["id"]: p for p in classics["presets"]}
    for make in SONGS:
        preset = make(presets)
        settle(preset["setup"]["song"])
        check(preset)
        found = [i for i, p in enumerate(classics["presets"]) if p["id"] == preset["id"]]
        if found:
            classics["presets"][found[0]] = preset
        else:
            classics["presets"].append(preset)
        clips = sum(len(t["clips"]) for t in preset["setup"]["song"]["tracks"])
        print(f"{preset['name']}: {len(preset['setup']['parts'])} parts, {clips} clips")
    CLASSICS.write_text(layout(classics) + "\n")


if __name__ == "__main__":
    sys.exit(main())
