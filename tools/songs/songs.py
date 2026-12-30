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
import itertools
import importlib.util
import json
import random
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLASSICS = ROOT / "shared/data/classics.json"
# Presets taken out of the app whose parts a song still borrows.
INGREDIENTS = ROOT / "tools/songs/ingredients.json"
SCAN = ROOT / "tools/probes/drum-scan-20261205-193340.json"

BEAT = 24
STEP = BEAT // 4
BAR = BEAT * 4
NAMED = 861  # the last wave of group 1 the GO:KEYS has (tools/kits/repair.py)

def kits_tool():
    spec = importlib.util.spec_from_file_location("repair", ROOT / "tools/kits/repair.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def sounding(part):
    """The keys of a kit part that sound on the GO:KEYS: those the scan found
    whole, and those the part gives a wave of its own (its kit settings)."""
    keys = json.loads(SCAN.read_text())[part["sound"].replace(".", "/")]["keys"]
    whole = {int(key) for key, tone in keys.items() if all(w <= NAMED for w in tone["waves"])}
    return whole | {change["block"]["key"] for change in part["kit"]}


# Clips ---------------------------------------------------------------------

VELOCITY = {"X": 120, "x": 100, "o": 80, "g": 50, "q": 35}
# Exact loudness, 1 to 9 (about 14 to 127), for drums shaped hit by hit: a
# ghost a third of the snare, a second kick under the first, hats accented
# across the bar (29 Dec: "very basic and mechanical… work with velocities").
VELOCITY |= {str(n): round(127 * n / 9) for n in range(1, 10)}


def steps(pattern):
    """A grid's hits: (step, velocity). Bars may be split by '|' or spaces."""
    cells = [c for c in pattern if c not in "| "]
    return [(i, VELOCITY[c]) for i, c in enumerate(cells) if c != "."]


def drums(**lines):
    """Notes from drum lines: name=(key, grid[, ticks late]), a step each."""
    notes = []
    for key, pattern, *late in lines.values():
        notes += [(step, [key], 1, velocity, *late) for step, velocity in steps(pattern)]
    return notes


def clip(name, bars, notes, swing=0, length_ticks=None, swing8=0):
    """A clip from (step, [notes], length in steps, velocity[, ticks late]) hits.

    `swing` delays every second 16th by that many ticks (2 is a triplet's),
    `swing8` every second eighth (4 is a triplet's); a swung note ends where
    its unswung length would, so it never overlaps the note on the next beat.
    A note's off goes no later than the clip's last tick, so it never wraps.
    """
    end = bars * BAR
    struck = []  # (on, off, pitch, velocity)
    for step, pitches, length, velocity, *late in notes:
        delay = (swing if step % 2 else 0) + (swing8 if step % 4 == 2 else 0)
        on = step * STEP + delay + sum(late)
        off = max(on + 1, on + (length_ticks if length_ticks else length * STEP) - delay - 1)
        off = min(off, end - 1)
        assert 0 <= on < end, f"{name}: step {step} outside {bars} bars"
        struck += [(on, off, pitch, velocity) for pitch in pitches]
    return {"name": name, "bars": bars, "notes": tidy(struck)}


def tidy(struck):
    """Notes (on, off, pitch, velocity) as the looper keeps them: one strike
    of a key at a tick (the louder, where two lines strike it at once), and
    each note ended before its key is struck again (a 32nd after a held
    sixteenth struck the key while it still sounded, a flam; 29 Dec). By
    tick, offs before ons, else in order."""
    loudest = {}
    for index, (on, off, pitch, velocity) in enumerate(struck):
        kept = loudest.get((on, pitch))
        if kept is None or velocity > struck[kept][3]:
            loudest[(on, pitch)] = index
    keep = sorted(loudest.values())  # in the order written, so velocities touched later stay the same
    starts = {}
    for index in keep:
        starts.setdefault(struck[index][2], []).append(struck[index][0])
    events = []
    for index in keep:
        on, off, pitch, velocity = struck[index]
        again = min((later for later in starts[pitch] if later > on), default=None)
        if again is not None:
            off = min(off, max(on + 1, again - 1))
        events += [(on, pitch, velocity), (off, pitch, 0)]
    events.sort(key=lambda e: (e[0], e[2] > 0))
    return [list(e) for e in events]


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


def voice(presets, preset, sound, index=0, *, keys=False, **settings):
    """A part of one of the app's presets with another sound of the
    catalogue ("MSB.LSB.PC"), its tone offsets back at 0."""
    copied = part(presets, preset, index, keys=keys, cutoff=0, resonance=0, attack=0, decay=0, release=0)
    copied["sound"] = sound
    return part({"_": {"setup": {"parts": [copied]}}}, "_", keys=keys, **settings)


def keyboard(presets, preset, tempo):
    kept = copy.deepcopy(presets[preset]["setup"]["keyboard"])
    [found] = [v for v in kept if v["setting"] == "tempo"]
    found["value"] = tempo
    return kept


NONE = 2  # a part's Effect: 0 Effect 1, 1 Effect 2, 2 None
EFFECT_1, EFFECT_2 = 0, 1
FROM_SOUND = 0  # an effect unit's type: the effect of the first part on it


def setting(keys, name, value):
    """A keyboard setting of a preset's, changed or added."""
    found = [kept for kept in keys if kept["setting"] == name]
    if found:
        found[0]["value"] = value
    else:
        keys.append({"setting": name, "value": value})


RED_PAD = 1  # an effect control's source


def effect(keys, unit, number=FROM_SOUND, slots=None, reverb=0, chorus=0, pad=()):
    """Effect 1, 2 or 3 ("effect-1", "effect-2", "keyboard-effect") of a
    preset: its type (Roland's MFX number, `shared/src/mfx.rs`; FROM_SOUND
    for the sound's own, Effect 3's 0 is Off), each setting by slot (the
    rest 0, as the app writes a type), how much of it goes on to the reverb
    and the chorus, and what the red pad moves: `(setting, amount)`, the
    setting as the type's n-th control from 1 (`EffectType::controls`),
    the amount −63 to 63. The pad reaches it through the keys' part (D-65)."""
    for kept in keys:  # the unit's settings before: 0, or gone where the new type has no such slot
        at = kept["setting"].get("effect-setting", {}) if isinstance(kept["setting"], dict) else {}
        if at.get("unit") == unit:
            kept["value"] = None if at["slot"] not in DEFAULTS.get(number, {at["slot"]: 0}) else 0
    keys[:] = [kept for kept in keys if kept["value"] is not None]
    setting(keys, {"effect-type": {"unit": unit}}, number)
    unknown = set(slots or {}) - set(DEFAULTS.get(number, slots or {}))
    assert not unknown, f"effect type {number} has no slot {sorted(unknown)}"
    setting(keys, {"effect-reverb": {"unit": unit}}, reverb)
    setting(keys, {"effect-chorus": {"unit": unit}}, chorus)
    for slot, value in (slots or {}).items():
        setting(keys, {"effect-setting": {"slot": slot, "unit": unit}}, value)
    for control in range(4):
        target, amount = pad[control] if control < len(pad) else (0, 0)
        for name, value in (("effect-control-source", RED_PAD if target else 0),
                            ("effect-control-target", target), ("effect-control-amount", amount)):
            setting(keys, {name: {"control": control, "unit": unit}}, value)


def room(keys, kind, time, level):
    """The keyboard's reverb: its type (`part::REVERB_TYPES`: 1–2 Room,
    3–4 Stage, 5–6 Hall), time and level; effects side by side."""
    for name, value in [("reverb-switch", 1), ("reverb-type", kind), ("reverb-time", time),
                        ("reverb-level", level), ("effect-chain", 7)]:
        setting(keys, name, value)


# MFX types and their settings by slot (`shared/src/mfx.rs`).
COMPRESSOR = 40  # attack, threshold, post gain (dB), low and high gain (15 flat), level
DELAY = 43  # left and right times (switch 1: a note, `mfx::NOTES`), feedback, damping, balance
ROTARY = 21  # speed (0 slow, 1 fast), woofer and tweeter rates, accel, levels, separation, level
SPIN = {0: 0, 1: 8, 2: 120, 3: 3, 4: 127, 5: 10, 6: 140, 7: 11, 8: 127, 9: 96, 10: 127}
SUPER_FILTER = 5  # filter, slope, cutoff, resonance, gain, sweep (an LFO), wave, rate, depth, attack, level
DJ_FILTER = {0: 0, 1: 1, 2: 127, 3: 30, 4: 0, 5: 0, 6: 0, 8: 216, 10: 0, 11: 50, 12: 127}
SWEEP_DOWN = [(1, -45)]  # the red pad closes the filter (Cutoff, its first control)
LO_FI = 57  # pre-filter, lo-fi, post filter, cutoff, low and high gain, balance, level
GLUE = {0: 20, 1: 50, 2: 6, 3: 15, 4: 15, 5: 127}  # a compressor on drums: +6 dB, threshold 50
REVERSE_DELAY = 50  # an MFX type (shared/src/mfx.rs)
DUSTY = {0: 3, 1: 2, 2: 1, 3: 13, 4: 15, 5: 15, 6: 60, 7: 100}  # lo-fi compress, 60 % wet
ROOM_1, ROOM_2, STAGE_1, STAGE_2, HALL_1, HALL_2 = 1, 2, 3, 4, 5, 6
JUNO_CHORUS = 1


def mix(preset, fx1, fx2, reverb, pans=None, chorus=None, dj=False):
    """A backing track mixed: Effect 1 and 2 each on a part, `(part index,
    type, settings by slot, send on to the reverb)` (type FROM_SOUND: that
    part's sound's own effect), every other part on None (a sound's own
    effect left out had made them sound "a basic keyboard demo"); the
    reverb `(type, time, level)`; parts panned `{index: pan}` (64 the
    middle); the chorus Juno's, `{index: send}`; with `dj`, Effect 3 (every
    part's) a low-pass filter left open that the red pad sweeps down, as a
    DJ's (D-65). An effect or the reverb
    given as None is kept as the preset has it (a song's, chosen with it),
    with the parts on that effect."""
    parts, keys = preset["setup"]["parts"], preset["setup"]["keyboard"]
    kept = {EFFECT_1 for _ in [fx1] if fx1 is None} | {EFFECT_2 for _ in [fx2] if fx2 is None}
    for each in parts:
        [found] = [v for v in each["values"] if v["setting"] == "effect"]
        if found["value"] not in kept:
            found["value"] = NONE
    for unit, fx in (("effect-1", fx1), ("effect-2", fx2)):
        if fx is None:
            continue
        index, number, slots, send = fx
        effect(keys, unit, number, slots, reverb=send)
        [found] = [v for v in parts[index]["values"] if v["setting"] == "effect"]
        found["value"] = EFFECT_1 if unit == "effect-1" else EFFECT_2
    if reverb:
        room(keys, *reverb)
    if dj:
        effect(keys, "keyboard-effect", SUPER_FILTER, DJ_FILTER, pad=SWEEP_DOWN)
    for index, pan in (pans or {}).items():
        [found] = [v for v in parts[index]["values"] if v["setting"] == "pan"]
        found["value"] = pan
    if chorus:
        setting(keys, "chorus-type", JUNO_CHORUS)
        setting(keys, "chorus-switch", 1)
        for index, send in chorus.items():
            [found] = [v for v in parts[index]["values"] if v["setting"] == "chorus-send"]
            found["value"] = send


SOUND = lambda index, send=40: (index, FROM_SOUND, None, send)  # noqa: E731
# Parts: 0 drums, 1 bass, 2 chords, 3 the keys (4 in the five-part ones).
MIX = {
    "backing-modal-jazz": (SOUND(2), SOUND(3), (ROOM_2, 64, 40), {2: 44, 3: 82}),
    "backing-two-five-one": (SOUND(2), SOUND(3), (ROOM_1, 60, 40), {2: 44, 3: 82}),
    "backing-bossa-nova": (SOUND(2), SOUND(3), (ROOM_2, 64, 40), {2: 42, 3: 82}),
    "backing-neo-soul": (SOUND(2), SOUND(3), (STAGE_1, 70, 45), {2: 46, 3: 82}),
    "backing-techno": ((0, COMPRESSOR, GLUE, 10), SOUND(1, 20), (STAGE_2, 80, 45), {2: 48, 3: 80}, None, True),
    "backing-trance": (SOUND(2, 50), SOUND(3, 50), (HALL_2, 90, 50), {2: 50, 3: 78}, None, True),
    "backing-synthwave": (SOUND(2, 50), SOUND(3, 50), (HALL_1, 90, 50), {2: 50, 3: 78}, {2: 50}, True),
    "backing-boom-bap": ((0, LO_FI, DUSTY, 10), SOUND(2), (ROOM_1, 50, 35), {2: 46, 3: 82}),
    "backing-trap": ((0, COMPRESSOR, GLUE, 10), SOUND(3, 50), (HALL_1, 80, 45), {2: 50, 3: 78}),
    "backing-funk": (SOUND(2, 30), SOUND(3), (ROOM_2, 60, 40), {2: 40, 3: 84}),
    "backing-disco-funk": (SOUND(2, 30), SOUND(4), (HALL_1, 70, 45), {2: 40, 3: 88, 4: 70}),
    "backing-reggaeton": ((0, COMPRESSOR, GLUE, 10), SOUND(3), (ROOM_2, 64, 40), {2: 50, 3: 80}),
    "backing-blues-shuffle": (SOUND(2), SOUND(3), (ROOM_2, 60, 40), {2: 44, 3: 82}),
    "backing-motown": (SOUND(2), SOUND(4), (STAGE_1, 64, 45), {2: 44, 3: 84}),
    "backing-rock": (SOUND(2, 30), SOUND(3, 30), (STAGE_2, 64, 40), {2: 40, 3: 84}),
    "backing-hard-bop": (SOUND(2), SOUND(3), (ROOM_2, 60, 40), {2: 44, 3: 82}),
    "backing-coltrane-pedal": (SOUND(2), SOUND(3), (STAGE_1, 70, 40), {2: 44, 3: 82}),
    "backing-poinciana": (SOUND(2), SOUND(3), (ROOM_1, 60, 40), {2: 44, 3: 82}),
    "backing-brush-ballad": (SOUND(2), SOUND(3, 50), (HALL_1, 80, 45), {2: 44, 3: 82}),
    "backing-jazz-boogaloo": (SOUND(2), SOUND(3), (ROOM_2, 60, 40), {2: 44, 3: 82}),
    "backing-afro-cuban": (SOUND(2), SOUND(3), (STAGE_1, 64, 40), {2: 44, 3: 82}),
    "backing-bebop": (SOUND(2), SOUND(3), (ROOM_1, 50, 35), {2: 44, 3: 82}),
    "backing-drum-and-bass": (SOUND(3, 50), SOUND(4), (HALL_1, 80, 45), {4: 84}),
    "backing-jungle": ((0, COMPRESSOR, GLUE, 10), None, (HALL_1, 80, 45), {3: 70}, {2: 40}, True),  # Effect 2 its own
    "backing-detroit-techno": ((0, COMPRESSOR, GLUE, 10), SOUND(2, 40), (STAGE_2, 80, 45), {2: 54, 3: 74},
                               {3: 40}, True),
    "backing-liquid-drum-and-bass": (None, SOUND(5, 40), (HALL_2, 100, 55),
                                     {2: 50, 3: 76, 4: 64}, {2: 30, 3: 40, 4: 40}, True),
    "backing-90s-house": ((0, COMPRESSOR, GLUE, 10), SOUND(1, 20), (STAGE_1, 64, 40), {2: 74}),
    "backing-piano-house": ((0, COMPRESSOR, GLUE, 10), SOUND(4), (STAGE_2, 70, 45), {2: 46, 3: 84, 4: 64}),
    "backing-downtempo": (None, None, (HALL_1, 80, 50), {2: 46, 3: 84, 4: 72, 5: 64}, {3: 60, 4: 30}),
}


QUALITY = {  # third, fifth, sixth, seventh above the root
    "m7": (3, 7, 9, 10), "7": (4, 7, 9, 10), "maj7": (4, 7, 9, 11),
    "m7b5": (3, 6, 8, 10), "m(maj7)": (3, 7, 9, 11), "m6": (3, 7, 9, 9), "": (4, 7, 9, 10), "m": (3, 7, 9, 10),
    "6": (4, 7, 9, 9),
}
PITCH = {"C": 0, "Db": 1, "D": 2, "Eb": 3, "E": 4, "F": 5, "Gb": 6, "G": 7,
         "Ab": 8, "A": 9, "Bb": 10, "B": 11}


def chord(name):
    """(pitch class, quality) from a name: "Ebm7" is (3, "m7")."""
    root = name[:2] if name[:2] in PITCH else name[:1]
    return PITCH[root], name[len(root):]


def low(pc):
    """The pitch class in the bass's lowest octave, E1 to D#2."""
    return 28 + (pc - 28) % 12


def degree_of(root, quality, degree):
    third, fifth, sixth, seventh = QUALITY[quality]
    note = root + {"r": 0, "9": 2, "3": third, "5": fifth, "6": sixth, "7": seventh,
                   "8": 12, "5d": fifth - 12}[degree]
    return note if note >= 28 else note + 12  # no lower than a bass's E1


def bass_line(changes, figures, velocity=100):
    """A bass line, a bar a chord. Bar n plays figure n (in turn), each a
    list of (step, degree, length in steps): degrees as `degree_of`, or
    "approach": a semitone into the next bar's root, from the side the note
    before it is on."""
    hits = []
    for bar, name in enumerate(changes):
        pc, quality = chord(name)
        root = low(pc)
        target = low(chord(changes[(bar + 1) % len(changes)])[0])
        before = root
        for step, degree, length in figures[bar % len(figures)]:
            if degree == "approach":
                note = target + 1 if before > target else target - 1
            else:
                note = degree_of(root, quality, degree)
            hits.append((bar * 16 + step, [note], length, velocity if step % 8 == 0 else velocity - 12))
            before = note
    return hits


WALK = [  # a walking bass's bars in turn: four quarters, into the next root
    [(0, "r", 4), (4, "3", 4), (8, "5", 4), (12, "approach", 4)],
    [(0, "r", 4), (4, "9", 4), (8, "3", 4), (12, "approach", 4)],
    [(0, "r", 4), (4, "5", 4), (8, "6", 4), (12, "approach", 4)],
    [(0, "r", 4), (4, "8", 4), (8, "7", 4), (12, "approach", 4)],
]


def shell(name):
    """A rootless voicing about middle C: the third, seventh and ninth of
    the root from C3 up, none above B4."""
    pc, quality = chord(name)
    root = 48 + (pc - 48) % 12
    third, _, _, seventh = QUALITY[quality]
    return sorted(n if n <= 71 else n - 12 for n in (root + third, root + seventh, root + 14))


def triad(name):
    """A close triad from G3 up, for pads."""
    pc, quality = chord(name)
    root = 55 + (pc - 55) % 12
    third, fifth, _, _ = QUALITY[quality]
    return sorted(n if n < 67 + 5 else n - 12 for n in (root, root + third, root + fifth))


def led(changes, voicing, low=48, high=72):
    """Each chord's voicing moved as a player's hand: every note in the
    octave, between `low` and `high`, that leaves the hand nearest where it
    was (voice leading), the first as `voicing` has it. Power chords move
    whole, as a guitarist's."""
    if voicing is power:
        return [voicing(name) for name in changes]
    hands, before = [], None
    for name in changes:
        notes = voicing(name)
        if before is not None:
            options = [[n + 12 * k for k in range(-2, 3) if low <= n + 12 * k <= high] or [n] for n in notes]
            best = None
            for hand in itertools.product(*options):
                hand = sorted(hand)
                if len(set(hand)) < len(hand) or hand[-1] - hand[0] > 14:
                    continue
                cost = sum(abs(a - b) for a, b in zip(hand, before))
                if best is None or cost < best[0]:
                    best = (cost, hand)
            notes = best[1] if best else notes
        hands.append(notes)
        before = notes
    return hands


def comp(changes, rhythm, velocity=70, voicing=shell):
    """Chords, a bar a chord, each bar in `rhythm`: (step, length) hits,
    voice-led (`led`)."""
    hands = led(changes, voicing)
    return [(bar * 16 + step, hands[bar], length, velocity - (6 if step % 4 else 0))
            for bar, name in enumerate(changes) for step, length in rhythm]


def kit(presets, sound, **settings):
    """A drum kit of the catalogue as a part, every key as it comes."""
    return voice(presets, "house-piano", sound, effect=NONE, chorus_send=0, **settings)


def backing(id_, name, parts, keys, scenes, tracks):
    """A backing track, named with its tempo ("Techno, 130 bpm")."""
    [tempo] = [v["value"] for v in keys if v["setting"] == "tempo"]
    return {"id": id_, "name": f"{name}, {tempo} bpm", "setup": {
        "parts": parts, "keyboard": keys,
        "song": {"quantise": 0, "scenes": scenes, "tracks": [
            {"muted": False, "from_keys": False, "length": 0, "clips": clips} for clips in tracks]}}}


def names(changes):
    """"Dm7 G7 Cmaj7": a section's chords, a run of one said once."""
    said = [c for i, c in enumerate(changes) if i == 0 or c != changes[i - 1]]
    return " ".join(said).replace("b", "♭")


def bass_clip(label, changes, figures, **swing):
    return clip(f"{label}: {names(changes)}", len(changes), bass_line(changes, figures), **swing)


SWING = 4  # a swung eighth's delay: the offbeat on a triplet's third (16 of 24 ticks); 8 was dotted, "a bit off"


def backing_drum_and_bass(presets):
    """Drum and bass, 174, F minor, the strong one of the three (29 Dec:
    "one proper drum and bass with stronger bassline"): a tight two-step on
    the Drum&Bs Kit, hard snares, sixteenth hats, each bar a little apart
    (the second kick moved, an open hat), a pickup closing the phrase; a
    rhythmic bass on Doze Bass 1 (the closest heard to a Reese, 5 Dec),
    brighter, on the kicks, jumping the octave and the seventh, with R&B
    Bass 7's sine an octave under it on the same line; Polar Night held
    over Fm9–D♭maj9–E♭6/9–Cm9, two bars each, up front (30 Dec: "hardly
    audible"); DirtyVoltage on the keys, punchy and dirty (Saw Lead 1 not
    liked); the Break the hats, the ride, the sub and the pad, a breakdown
    ("scene 4 is empty")."""
    progression = [[53, 56, 60, 63], [49, 53, 56, 60], [51, 55, 58, 60], [48, 51, 55, 58]]
    roots = [41, 37, 39, 36]  # F2, D♭2, E♭2, C2
    K, S, G, HAT, OPEN, RIDE, CRASH_ = 36, 40, 38, 42, 46, 51, 49
    base = dict(kick=(K, "x.........x....."), snare=(S, "....X.......X..."), ghost=(G, "..........q....."),
                hat=(HAT, "oqgqoqgqoqgqoqgq"))
    groove = clip("Two-step", 8, phrase(
        base | dict(crash=(CRASH_, "o...............")),
        base | dict(kick=(K, "x.........x.x...")),
        base | dict(kick=(K, "x.......x.x.....")),
        base | dict(open=(OPEN, "..............o.")),
        base,
        base | dict(kick=(K, "x.x.......x.....")),
        base | dict(ghost=(G, ".......q......q.")),
        base | dict(snare=(S, "....X.......X..o"), open=(OPEN, "..........o....."))))
    intro = clip("Hats and ride", 2, phrase(
        dict(hat=base["hat"], ride=(RIDE, "o...o...o...o...")),
        dict(hat=base["hat"], ride=(RIDE, "o...o...o...o..."), ghost=(G, "............q.q."))))
    bass = [(pair * 32 + step, [root + shift], length, velocity)
            for pair, root in enumerate(roots)
            for step, shift, length, velocity in
            [(0, 0, 3, 124), (3, 0, 2, 106), (6, 12, 2, 112), (10, 0, 4, 124), (14, 7, 2, 108),
             (16, 0, 3, 124), (19, 0, 1, 104), (22, 12, 2, 112), (26, 0, 4, 122), (30, 10, 2, 110)]]
    pad = [(pair * 2, 0, notes, 32, 72) for pair, notes in enumerate(progression)]
    changes = "Fm9 D♭maj9 E♭6/9 Cm9"
    return backing(
        "backing-drum-and-bass", "Drum and Bass in F minor",
        [part(presets, "drum-and-bs-kit-whole", effect=NONE, reverb_send=10),
         voice(presets, "house-piano", "87.66.81", effect=NONE, chorus_send=0, reverb_send=0, level=120),
         voice(presets, "house-piano", "87.67.3", effect=NONE, chorus_send=0, reverb_send=0, level=110, octave=-1),
         voice(presets, "house-piano", "87.71.58", effect=NONE, chorus_send=0, reverb_send=50, level=100),
         voice(presets, "model-lead", "87.68.83", keys=True)],
        keyboard(presets, "model-lead", 174),
        ["Intro", "Groove", "Full", "Break"],
        [[intro, groove, groove, copy.deepcopy(intro)],
         [EMPTY, clip(f"Bass: {changes}", 8, bass), "same", EMPTY],
         [EMPTY, clip(f"Sub: {changes}", 8, bass), "same", "same"],
         [clip(f"Pad: {changes}", 8, chords(pad)), EMPTY, clip(f"Pad: {changes}", 8, chords(pad)), "same"]])


def backing_piano_house(presets):
    """90s piano house, 124, A minor (once the song Piano House Groove,
    ours): a Dorian vamp, Am9 and D9 over A, a bar each, in place of the
    sweet Am7–Dm7–G7–Cmaj7 ("boring and plain and sweet"); SA Dance Pno's
    stabs, short and hard, in a two-bar riff; an organ bass on the A,
    jumping the octave off the beat; a 909 with congas, a shaker and a
    tambourine; VoX Chopper's chopped voices in one scene; House Piano on
    the keys."""
    voicings = [[57, 60, 64, 67, 71], [57, 60, 64, 66, 69]]  # Am9; D9 over A: C E F♯ A
    riff = [[(0, 1, 104), (3, 1, 92), (6, 2, 98), (10, 1, 90), (12, 1, 96)],
            [(2, 1, 94), (4, 1, 88), (7, 2, 98), (11, 1, 90), (14, 2, 96)]]
    piano = [(bar, step, voicings[bar % 2], length, velocity)
             for bar in range(4) for step, length, velocity in riff[bar % 2]]
    bass = [(bar * 16 + step, [33 + shift], 2, velocity)
            for bar in range(4)
            for step, shift, velocity in [(2, 0, 105), (6, 12, 95), (10, 0, 105), (14, 12, 95)]]
    chop = [(bar * 2, 0, [57, 64], 32, 64) for bar in range(2)]
    kick, clap, opened, tambourine, shaker = 36, 39, 46, 54, 82
    groove = dict(
        kick=(kick, "x...x...x...x..."), clap=(clap, "....x.......x..."),
        opened=(opened, "..o...o...o...o."), shaker=(shaker, "qgqgqgqgqgqgqgqg"),
        tambourine=(tambourine, "....g.......g..."),
        conga=(63, "...g..o....g.o.."), low_conga=(64, "o.......o..g...."), slap=(62, "......g.......g."))
    beat = clip("Beat", 1, drums(**groove), swing=2)
    intro = clip("Kick and congas", 1, drums(kick=groove["kick"], conga=groove["conga"],
                                              low_conga=groove["low_conga"], shaker=groove["shaker"]), swing=2)
    lift = clip("No kick", 1, drums(clap=groove["clap"], shaker=groove["shaker"], conga=groove["conga"]), swing=2)
    changes = "Am9 D9/A"
    return backing(
        "backing-piano-house", "Piano House in A minor",
        [part(presets, "909-kit-rebuilt", effect=NONE, reverb_send=20),
         part(presets, "house-organ-bass", effect=NONE),
         voice(presets, "house-piano", "87.64.34", effect=NONE, chorus_send=0, reverb_send=30, level=70),
         voice(presets, "house-piano", "87.70.64", effect=NONE, chorus_send=0, reverb_send=40, level=50),
         part(presets, "house-piano", keys=True)],
        keyboard(presets, "house-piano", 124),
        ["Intro", "Groove", "With piano", "Full", "Break"],
        [[intro, beat, beat, beat, lift],
         [EMPTY, clip(f"Bass: A", 4, bass), "same", "same", "same"],
         [EMPTY, EMPTY, clip(f"Piano: {changes}", 4, chords(piano)), "same", "same"],
         [EMPTY, EMPTY, EMPTY, clip(f"Voices: {changes}", 4, chords(chop)), "same"]])


def borrow(keys, presets, preset, source, unit, reverb=None, chorus=None):
    """An effect unit set as one of the app's presets has one of its own:
    `preset`'s `source` unit ("effect-1" …) copied to `unit`, its type,
    settings and sends (the red pad left off)."""
    kept = presets[preset]["setup"]["keyboard"]
    found = lambda name: [k["value"] for k in kept  # noqa: E731
                          if isinstance(k["setting"], dict) and k["setting"].get(name, {}).get("unit") == source]
    slots = {k["setting"]["effect-setting"]["slot"]: k["value"] for k in kept
             if isinstance(k["setting"], dict) and k["setting"].get("effect-setting", {}).get("unit") == source}
    [number] = found("effect-type")
    effect(keys, unit, number, slots, reverb=found("effect-reverb")[0] if reverb is None else reverb,
           chorus=found("effect-chorus")[0] if chorus is None else chorus)


def backing_downtempo(presets):
    """Downtempo, 84, in Air's way (Moon Safari's): ours. A minor line
    cliché, the 60s French film music they took from (Am, Am(maj7), Am7,
    Am6: the top voice falling a semitone a bar), then Fmaj7 Dm7 Bm7♭5
    E7♭9. A lazy break on the Lo-fi Kit, swung a triplet's; Femme Bass in
    a melodic riff, as Air's violin bass; Femme Rhodes through its phaser,
    the falling voice on top; Solina strings swelling, the line an octave
    up; a Moog line gliding down in one scene; Femme MS-20 Lead, flanged,
    on the keys."""
    changes = ["Am", "Am(maj7)", "Am7", "Am6", "Fmaj7", "Dm7", "Bm7b5", "E7"]
    groove = clip("Lazy break", 2, drums(
        kick=(36, "x.......x.x..... x......x..x....."),
        snare=(38, "....x.......x... ....x.......x..g"),
        hat=(42, "o.g.o.gqo.g.o.gq o.g.o.gqo.g.o.g.")), swing=2)
    intro = clip("Hats and rim", 2, drums(
        rim=(37, "....g.......g... ....g.......g..."),
        hat=(42, "o.g.o.gqo.g.o.gq o.g.o.gqo.g.o.g.")), swing=2)
    figure = [[(0, "r", 5), (6, "5", 2), (8, "8", 2), (10, "7", 2), (12, "5", 2), (14, "3", 2)],
              [(0, "r", 3), (3, "r", 3), (6, "5", 2), (8, "6", 4), (12, "5", 2), (14, "approach", 2)]]
    # The Rhodes's voicings: C and E held, the top voice falling A G♯ G F♯;
    # then F's, D's, B's and E's with the falling line's next notes.
    voicings = [[60, 64, 69], [60, 64, 68], [60, 64, 67], [60, 64, 66],
                [57, 60, 64, 65], [57, 60, 62, 65], [57, 59, 62, 65], [56, 59, 62, 65]]
    rhodes = clip(f"Rhodes: {names(changes)}", 8, chords(
        [(bar, step, notes, length, velocity) for bar, notes in enumerate(voicings)
         for step, length, velocity in [(0, 9, 60), (10, 6, 50)]]), swing=2)
    strings = clip(f"Strings: {names(changes)}", 8, chords(
        [(bar, 0, [n + 12 for n in notes[-2:]], 16, 50) for bar, notes in enumerate(voicings)]))
    # The Moog: long notes gliding down, a bar or two each, E5 to G♯4.
    line = [(0, 0, [76], 24, 80), (1, 8, [74], 8, 72), (2, 0, [72], 16, 76), (3, 0, [71], 16, 72),
            (4, 0, [69], 24, 78), (5, 8, [72], 8, 70), (6, 0, [71], 16, 74), (7, 0, [68], 16, 72)]
    keys = keyboard(presets, "femme-ms-20-lead", 84)
    borrow(keys, presets, "femme-rhodes", "effect-2", "effect-1", reverb=50)  # its phaser
    borrow(keys, presets, "femme-ms-20-lead", "effect-1", "effect-2", reverb=50)  # its flanger
    return backing(
        "backing-downtempo", "Downtempo in A minor",
        [part(presets, "lo-fi-kit", effect=NONE, reverb_send=15),
         part(presets, "femme-bass", effect=NONE),
         part(presets, "femme-rhodes", effect=EFFECT_1, level=64),
         part(presets, "solina-strings", effect=NONE, level=45),
         part(presets, "all-i-need-moog", effect=NONE, level=60, reverb_send=70),
         part(presets, "femme-ms-20-lead", keys=True, effect=EFFECT_2)],
        keys,
        ["Intro", "Groove", "With Rhodes", "Full", "With Moog", "Break"],
        [[intro, groove, groove, groove, groove, intro],
         [EMPTY, bass_clip("Riff", changes, figure, swing=2), "same", "same", "same", "same"],
         [EMPTY, EMPTY, rhodes, "same", "same", "same"],
         [EMPTY, EMPTY, EMPTY, strings, "same", "same"],
         [EMPTY, EMPTY, EMPTY, EMPTY, clip("Moog", 8, chords(line))]])


def backing_detroit_techno(presets):
    """Detroit techno, 126, in A: parallel chords, as Derrick May's and Kevin
    Saunderson's chord memories played them, JUNO-D Maj7 from one key on
    each root (A F D E), stabbed off the beat; a SH-101 bass on the roots
    and octaves only, so the chords' thirds never clash; Stringship in open
    fifths; a 909 with a ride and a rim; Electrostars on the keys."""
    roots = [57, 53, 50, 52]  # A3, F3, D3, E3
    bass_roots = [33, 41, 38, 40]  # A1, F2, D2, E2
    stabs = [(bar, step, [root], length, velocity)
             for bar, root in enumerate(roots)
             for step, length, velocity in [(0, 2, 96), (3, 1, 80), (10, 2, 88), (13, 1, 76)]]
    bass = [(bar * 16 + step, [root + shift], length, velocity)
            for bar, root in enumerate(bass_roots)
            for step, shift, length, velocity in
            [(0, 0, 2, 108), (3, 0, 1, 92), (6, 12, 1, 88), (8, 0, 2, 100), (11, 7, 1, 86), (14, 12, 2, 90)]]
    strings = [(bar, 0, [root, root + 7, root + 12], 16, 54) for bar, root in enumerate(roots)]
    groove = dict(
        kick=(36, "x...x...x...x..."), clap=(39, "....o.......o..."),
        closed=(42, "gqxqgqxqgqxqgqxq"), opened=(46, "..o...o...o...o."),
        ride=(51, "q...q...q...q..."), rim=(37, "...g......g..g.."))
    beat = clip("Beat", 1, drums(**groove))
    intro = clip("Kick and hats", 1, drums(kick=groove["kick"], closed=groove["closed"], rim=groove["rim"]))
    lift = clip("Hats and ride", 1, drums(closed=groove["closed"], opened=groove["opened"], ride=groove["ride"]))
    changes = "A F D E"
    return backing(
        "backing-detroit-techno", "Detroit Techno in A",
        [part(presets, "909-kit-rebuilt", effect=NONE, reverb_send=15),
         voice(presets, "house-piano", "87.66.70", effect=NONE, chorus_send=0, reverb_send=0),
         voice(presets, "house-piano", "87.69.97", effect=NONE, chorus_send=0, reverb_send=35, level=80),
         voice(presets, "house-piano", "87.71.34", effect=NONE, chorus_send=0, reverb_send=50, level=50),
         voice(presets, "house-piano", "87.69.121", keys=True, chorus_send=0, reverb_send=35)],
        keyboard(presets, "house-piano", 126),
        ["Intro", "Groove", "With chords", "Full", "Break"],
        [[intro, beat, beat, beat, lift],
         [EMPTY, clip(f"Bass: {changes}", 4, bass), "same", "same"],
         [EMPTY, EMPTY, clip(f"Chords: {changes}", 4, chords(stabs)), "same", "same"],
         [EMPTY, EMPTY, EMPTY, clip(f"Strings: {changes}", 4, chords(strings)), "same"]])


def backing_berlin_techno(presets):
    """Berlin techno, 132, F minor, in the dub techno way of Basic Channel
    and the clubs it played in: a hard kick with a low rumble after each
    beat (Foundation's sub, three sixteenths), JUNO Poly's short minor
    chord off the beat through a band-pass swept slowly (Effect 1) into a
    long tape echo (Effect 2, effects in a row), Techno Pizz's metallic
    sixteenths into the echo too, in two scenes; Periscope on the keys."""
    vamp = ["Fm7"] * 4
    rumble = [[(step + beat * 4, "r", 1) for beat in range(4) for step in (1, 2, 3)]]
    chord_ = clip("Chord: Fm7", 2, chords(
        [(bar, step, [56, 60, 63], 1, velocity) for bar in range(2)
         for step, velocity in [(3, 84), (10, 76)] + ([(14, 70)] if bar else [])]))
    seq = clip("Sequence: F", 1, [(step, [65 + (12 if step % 3 == 2 else 0)], 1, 70 if step % 4 else 84)
                                 for step in range(16)])
    groove = dict(
        kick=(36, "X...X...X...X..."), closed=(42, "q.g.q.g.q.g.q.g."),
        opened=(46, "..o...o...o...o."), ride=(51, "..g...g...g...g."))
    beat = clip("Beat", 1, drums(**groove))
    clapped = clip("With clap", 1, drums(**groove, clap=(39, "....o.......o...")))
    intro = clip("Kick", 1, drums(kick=groove["kick"], closed=groove["closed"]))
    keys = keyboard(presets, "house-piano", 132)
    room(keys, HALL_1, 90, 45)
    setting(keys, "effect-chain", 10)  # in a row: the chord's filter into the echo
    fx(keys, "effect-1", SUPER_FILTER, {0: 1, 2: 70, 3: 70, 10: 60})
    fx(keys, "effect-2", TAPE_ECHO, {1: 60, 2: 80, 11: 80}, reverb=40)
    effect(keys, "keyboard-effect", SUPER_FILTER, DJ_FILTER, pad=SWEEP_DOWN)
    return backing(
        "backing-berlin-techno", "Berlin Techno in F minor",
        [kit(presets, "86.64.10", reverb_send=10),
         voice(presets, "house-piano", "87.66.57", effect=NONE, chorus_send=0, reverb_send=0),
         voice(presets, "house-piano", "87.69.43", effect=EFFECT_1, chorus_send=0, reverb_send=40,
               decay=-30, release=-25, level=85),
         voice(presets, "house-piano", "87.70.21", effect=EFFECT_2, chorus_send=0, reverb_send=30, level=60),
         # The keys through the chord's swept filter too, as the user keeps it
         # (30 Dec, "keep the filter").
         voice(presets, "house-piano", "87.69.99", keys=True, effect=EFFECT_1, chorus_send=0, reverb_send=35)],
        keys,
        ["Intro", "Groove", "With chord", "Full", "Break"],
        [[intro, beat, beat, clapped, EMPTY],
         [EMPTY, bass_clip("Rumble", vamp[:1], rumble), "same", "same"],
         [EMPTY, EMPTY, chord_, "same", "same"],
         [EMPTY, EMPTY, EMPTY, seq, "same"]])


def phrase(*bars):
    """Drum notes from bars of lines, each bar its own: name=(key, grid[,
    ticks late]); a line a bar doesn't have rests there. Names may repeat a
    key (`snare32`: the same snare a 32nd late, for a rush)."""
    names_ = list(dict.fromkeys(name for bar in bars for name in bar))
    lines = {}
    for name in names_:
        key, *late = next(bar[name] for bar in bars if name in bar)[::2]
        grid = " ".join(bar[name][1] if name in bar else "." * 16 for bar in bars)
        lines[name] = (key, grid, *late)
    return drums(**lines)


def backing_jungle(presets):
    """Jungle, 165, G minor, after Roni Size and Reprazent's "Sounds Fresh"
    (2017 re-edit) as measured from a clip the user gave on 29 Dec (its
    tempo, where its kick and snare fall and how loud, when its double bass
    plays against the kick; nothing of it kept), never its tune. Picked by
    ear on 30 Dec from three grooves on two kits ("scenes 3,4,5 are
    closest. especially 4"), and played on three of the Jazz Kit's sounds
    only, the user's ("use C2, E2 and F3 cymbal for the drums. these match
    roni size the most"): its kick (C2), a rim shot for the snare (E2) and
    the ride's bell (F3). The drums bar by bar as the track plays round
    6:30 (below), the rim soft; Downright Bs low (G1 to G2), a short riff
    in the kick's gaps, moved out of the way of each bar's kicks and rims,
    Gm two bars, E♭ two; a middle eight of bass and pad. Distant Sun's pad quietly under all;
    Pure Nylon, a nylon guitar, on the keys, as Reprazent's live guitars
    (30 Dec: Ambi Shaku "does not work as a lead", "acoustic guitar"),
    through a reverse delay; the rim's filter darker (cutoff 100): both the
    user's own settings (30 Dec, "i added reverse delay to guitar")."""
    K, RIM, BELL = 36, 40, 53  # C2, E2, F3 on the Jazz Kit
    # The rim and bell rolling fast and quiet behind it, a texture that
    # moves bar to bar (30 Dec: "a very steady pattern when it does not
    # work like that… faster, rolling, but delicate in the background to
    # add to the texture"): sixteenths at 1 to 3 (about 14 to 42), the
    # in-between ones a tick late, gaps and swells different each bar of
    # four; the rim's ghosts rolling round its two hits, never on them.
    def split(grid):  # the on-beat sixteenths, and the in-between ones a tick late
        return ("".join(c if i % 2 == 0 else "." for i, c in enumerate(grid)),
                "".join(c if i % 2 else "." for i, c in enumerate(grid)))
    ghosts = ["..1....21.....12", ".1.1...2.1...1.1", "...1.1.21....121", "..21...1.1..1.21"]

    def bars_of(bells):
        bars = []
        for index in range(8):
            on, off = split(bells[index % 4])
            bar = dict(kick=(K, "5.......4......." if index % 2 == 0 else "5.........4....."),
                       snare=(RIM, "....4.....4....."), ghost=(RIM, ghosts[index % 4], 1),
                       bell=(BELL, on), bell_off=(BELL, off, 1))
            if index == 7:  # the break closing the eight
                bar |= dict(kick=(K, "5...4.4........."), snare=(RIM, "..........4...2."),
                            ghost=(RIM, "..1....1.1.1....", 1))
            bars.append(bar)
        return bars
    break_ = bars_of(["3.21..2.31.1..12", "3..1.2.13.21.1..", "31..2.1.3.1..21.", "3.1.21..31.2..1."])
    rolling = bars_of(["3.21312.31213.12", "31213.2131.13121", "3121.1213121.212", "31.13121312.3122"])
    roots = [31, 31, 27, 27, 31, 31, 27, 27]  # G1 G1 E♭1 E♭1, the bass low as measured
    third, below = {31: 3, 27: 4}, {31: 29, 27: 26}  # B♭ over G, G over E♭; F under G, D under E♭
    riff = [(0, 0, 3, 94), (3, 12, 1, 78), (9, "3", 2, 82), (13, 7, 1, 74)]  # sparer, round the kicks
    bass = []
    for index, root in enumerate(roots):
        notes = [(step, third[root] if shift == "3" else shift, length, velocity)
                 for step, shift, length, velocity in riff]
        if index % 2:  # a pickup on the scale note under the next root
            notes.append((15, below[roots[(index + 1) % 8]] - root, 1, 70))
        # Out of the way of this bar's kicks and rims: a sixteenth later, or left out.
        busy = {step for line in ("kick", "snare") for step, _ in steps(break_[index][line][1])} - {0}
        placed = []
        for step, shift, length, velocity in notes:
            step = step + 1 if step in busy else step
            if step < 16 and step not in busy and step not in {s_ for s_, *_ in placed}:
                placed.append((step, shift, length, velocity))
        for step, shift, length, velocity in placed:
            bass.append((index * 16 + step, [root + shift], length, velocity))
    pad = [(0, 0, [55, 58, 62], 32, 50), (2, 0, [55, 58, 63], 32, 50)]  # Gm, E♭
    keys = keyboard(presets, "house-piano", 165)
    # The guitar's reverse delay as the user set it: its threshold 46, its
    # reverse time 1319; on to the reverb at 40.
    fx(keys, "effect-2", REVERSE_DELAY, {0: 46, 2: 1319}, reverb=40)
    for each in keys:  # its first control from source 96, at 0, as the user left it
        at = each["setting"]
        if isinstance(at, dict) and at.get("effect-control-source", at.get("effect-control-target", {})) == {"unit": "effect-2", "control": 0}:
            each["value"] = 96 if "effect-control-source" in at else 1
    return backing(
        "backing-jungle", "Jungle in G minor",
        [kit(presets, "120.0.33", reverb_send=30, level=95),
         voice(presets, "house-piano", "87.66.30", effect=NONE, chorus_send=0, reverb_send=10, level=112),
         voice(presets, "house-piano", "87.71.48", effect=NONE, chorus_send=0, reverb_send=60, level=46),
         voice(presets, "house-piano", "87.65.116", keys=True, chorus_send=0, reverb_send=40, effect=EFFECT_2)],
        keys,
        ["Break", "Rolling", "Middle eight"],
        [[clip("Break", 8, phrase(*break_)), clip("Rolling", 8, phrase(*rolling)), EMPTY],
         [clip("Riff: Gm E♭", 8, bass), "same", "same"],
         [clip("Pad: Gm E♭", 4, chords(pad)), "same", "same"]])


def backing_liquid(presets):
    """Liquid funk, 172, F major, atmospheric and jazzy, in the way of
    Takuya Nakamura's "Liquid Nice", Calibre and Peshay (29 Dec: the funky
    stabs and hard drums "way too harsh and too strong"), never their tunes:
    its drums and its bass's way of moving measured from "Liquid Nice"
    (below); Garage Bass2 holding its roots (30 Dec, the user's pick);
    electric pianos only, jazzier: Stage EP 2's Rhodes in long ninths over
    Fmaj9 Em7 Dm9 G13, two bars each, FM Chorus EP comping, Tine EP high and
    soft under them, a long hall;
    Mute Tp, the muted trumpet, Nakamura's instrument, on the keys."""
    voicings = [[57, 60, 64, 67], [55, 59, 62, 64], [53, 57, 60, 64], [53, 57, 59, 64]]  # Fmaj9 Em7 Dm9 G13
    roots = [41, 40, 38, 43]  # F2 E2 D2 G2
    # As "Liquid Nice" plays round 2:20 (measured from the user's clip, 30
    # Dec; nothing of it kept), a cycle of four bars, twice: the kick a
    # two-step on 1 and the and of 3, a softer one on the next eighth after
    # the one (the user's reading of the low end, "two-step, bass with it");
    # the snare soft on 2 and 4, soft extra ones round it, a ghost roll in
    # the third bar; hats on every sixteenth at the measured weights, the
    # loudest with the snares, the in-between ones a tick late. On the
    # Analog Kit, soft (30 Dec: "drums are too acoustic… more electronic
    # but soft", "analog kit is better here"): its 808 kick, snare and hats,
    # the snare low; the extra snares gone
    # for a shaker, steady and quiet on every sixteenth ("the rim shots are
    # a mess, they should be steady and low volume, maybe shakers").
    K, S, HAT, OPEN, SHAKER, CRASH_ = 36, 38, 42, 46, 82, 49

    def split(grid):  # the on-beat sixteenths, and the in-between ones a tick late
        return ("".join(c if i % 2 == 0 else "." for i, c in enumerate(grid)),
                "".join(c if i % 2 else "." for i, c in enumerate(grid)))

    # The kick stronger (30 Dec, "stronger kick", "a bit stronger still").
    cycle = [("9.7.......9.....", "....5.......4...", "33435533322.6644"),
             ("9.6.......8.....", "....5.......4...", "2333663423436543"),
             ("9.7..6....9.....", "....5.......4...", "223364.4212.3623"),
             ("9.6.......8....4", "....5.......4...", "2222544422256411")]
    shaker_on, shaker_off = split("2" * 16)
    bars = []
    for index in range(8):
        kick, snare, hats = cycle[index % 4]
        on, off = split(hats)
        bar = dict(kick=(K, kick), snare=(S, snare), hat=(HAT, on), hat_off=(HAT, off, 1),
                   shaker=(SHAKER, shaker_on), shaker_off=(SHAKER, shaker_off, 1))
        if index == 0:
            bar |= dict(crash=(CRASH_, "4..............."))
        if index == 7:  # an open hat closing the eight
            bar |= dict(hat_off=(HAT, split(hats)[1][:13] + "...", 1), open=(OPEN, "..............3."))
        bars.append(bar)
    groove = clip("Two-step", 8, phrase(*bars))
    intro = clip("Hats and shaker", 2, phrase(*[dict(hat=(HAT, split(c[2])[0]), hat_off=(HAT, split(c[2])[1], 1),
                                                 shaker=(SHAKER, shaker_on), shaker_off=(SHAKER, shaker_off, 1))
                                            for c in cycle[:2]]))
    # The bass as the track's moves (never its notes): a held root, struck
    # with the kick on the and of 3 and held over the next bar, a short
    # figure of the notes a semitone and a tone under it leading in.
    bass = [(pair * 32 + step, [root + shift], length, velocity)
            for pair, root in enumerate(roots)
            for step, shift, length, velocity in
            [(0, -1, 3, 84), (4, -2, 2, 72), (6, -1, 3, 78), (10, 0, 20, 92)]]
    # Long ninths, struck softly and let ring (the funky stabs were "too harsh").
    rhodes = [(pair * 2 + bar, step, notes, length, velocity)
              for pair, notes in enumerate(voicings)
              for bar, step, length, velocity in [(0, 0, 14, 58), (1, 6, 10, 52)]]
    # Jazzier, electric pianos only (30 Dec: "no strings and borealis, more
    # electronic pianos"): Tine EP holding the chords high and soft under
    # it, and FM Chorus EP comping, short chords off the beat, a few a bar
    # (the Wurly's sound "a little bit off"; FM Chorus EP and Tine EP's
    # level 74 the user's own, 30 Dec).
    tine = [(pair * 2, 0, [n + 12 for n in notes[1:]], 32, 44) for pair, notes in enumerate(voicings)]
    wurly = [(pair * 2 + bar, step, notes[1:], 2, velocity)
             for pair, notes in enumerate(voicings)
             for bar, step, velocity in [(0, 3, 50), (0, 10, 44), (1, 3, 46), (1, 13, 42)]]
    changes = "Fmaj9 Em7 Dm9 G13"
    return backing(
        "backing-liquid-drum-and-bass", "Liquid Funk in F",
        [kit(presets, "120.0.26", reverb_send=30, level=80),
         voice(presets, "house-piano", "87.66.128", effect=NONE, chorus_send=0, reverb_send=10, level=95),
         voice(presets, "house-piano", "87.64.60", effect=NONE, chorus_send=0, reverb_send=55, level=64),
         voice(presets, "house-piano", "87.73.15", effect=NONE, chorus_send=0, reverb_send=50, level=56),
         voice(presets, "house-piano", "87.64.74", effect=NONE, chorus_send=0, reverb_send=70, level=74),
         voice(presets, "house-piano", "87.67.112", keys=True, chorus_send=0, reverb_send=50)],
        keyboard(presets, "house-piano", 172),
        ["Intro", "Groove", "With Rhodes", "Full", "Break"],
        [[intro, groove, groove, groove, EMPTY],
         [EMPTY, clip(f"Bass: {changes}", 8, bass), "same", "same", EMPTY],
         [clip(f"Rhodes: {changes}", 8, chords(rhodes)), EMPTY, "same", "same", "same"],
         [EMPTY, EMPTY, EMPTY, clip(f"FM EP: {changes}", 8, chords(wurly)), "same"],
         [clip(f"Tine EP: {changes}", 8, chords(tine)), "same", "same", "same", "same"]])


def backing_90s_house(presets):
    """90s house, 121, D minor, taking ideas from Crystal Waters's "Gypsy
    Woman" (1991), never its riff: an organ riff that carries the bass and
    the chords at once, a low note on the one and stabs after it, dry
    drums, a shaker and room; Sliced Choir's chopped voices in one scene;
    the 90s House Organ on the keys, to play a riff of your own."""
    changes = ["Dm7", "Dm7", "Gm7", "Am7"]
    low_roots = [38, 38, 43, 45]  # D2, D2, G2, A2
    voicings = [[57, 60, 65], [57, 60, 65], [58, 62, 65], [57, 60, 64]]
    riff = [(bar, step, [low_roots[bar] + shift] if low else voicings[bar], length, velocity)
            for bar in range(4)
            for step, low, shift, length, velocity in
            [(0, True, 0, 2, 104), (3, False, 0, 1, 86), (6, False, 0, 2, 82),
             (8, True, 12, 1, 92), (10, False, 0, 1, 84), (13, False, 0, 2, 80)]]
    choir = [(bar, 0, voicings[bar], 16, 58) for bar in range(4)]
    groove = dict(
        kick=(36, "x...x...x...x..."), clap=(39, "....x.......x..."),
        closed=(42, "..g...g...g...g."), opened=(46, "..............o."),
        shaker=(82, "qgqgqgqgqgqgqgqg"))
    beat = clip("Beat", 1, drums(**groove), swing=2)
    intro = clip("Kick and shaker", 1, drums(kick=groove["kick"], shaker=groove["shaker"]), swing=2)
    lift = clip("Shaker and clap", 1, drums(clap=groove["clap"], shaker=groove["shaker"]), swing=2)
    return backing(
        "backing-90s-house", "90s House in D minor",
        [kit(presets, "86.64.7", reverb_send=10),
         part(presets, "gypsy-house-organ", 0, effect=NONE),
         voice(presets, "house-piano", "87.70.43", effect=NONE, chorus_send=0, reverb_send=40, level=55),
         part(presets, "gypsy-house-organ", 0, keys=True)],
        keyboard(presets, "gypsy-house-organ", 121),
        ["Intro", "Groove", "With voices", "Break", "Back in"],
        [[intro, beat, beat, lift, beat],
         [EMPTY, clip(f"Organ: {names(changes)}", 4, chords(riff)), "same", "same", "same"],
         [EMPTY, EMPTY, clip(f"Voices: {names(changes)}", 4, chords(choir)), "same"]])


def backing_modal_jazz(presets):
    """Modal jazz in D Dorian, 132: eight bars of Dm7 and eight of E♭m7, the
    form of "So What" and "Impressions" (a form, no one's tune). Walking
    acoustic bass, a swung ride, a Rhodes now and then."""
    a, b = ["Dm7"] * 8, ["Ebm7"] * 8
    ride = clip("Ride", 2, drums(
        ride=(51, "x...x.g.x...x.g. x...x.g.x...x.g."),
        pedal=(44, "....o.......o... ....o.......o..."),
        kick=(36, "q...q...q...q... q...q...q...q..."),
        snare=(38, "................ ..........q...g.")), swing8=SWING)
    # The Charleston every other bar.
    rhodes = lambda changes: clip(  # noqa: E731
        f"Rhodes: {names(changes)}", 8,
        [hit for hit in comp(changes, [(0, 5), (6, 2)], 65) if hit[0] // 16 % 2 == 0], swing8=SWING)
    return backing(
        "backing-modal-jazz", "Modal Jazz in D",
        [kit(presets, "120.0.33", reverb_send=20),
         voice(presets, "house-piano", "87.66.28", effect=NONE, chorus_send=0, reverb_send=10),  # Ac Bass 3
         voice(presets, "house-piano", "87.64.6", effect=NONE, level=60, chorus_send=0),  # Rich Grand 1, a pianist's fourths
         voice(presets, "house-piano", "87.68.33", keys=True, chorus_send=0, reverb_send=30)],
        keyboard(presets, "house-piano", 132),
        ["Intro", "A: Dm7", "B: E♭m7", "A, no Rhodes", "B, no Rhodes"],
        [[ride, ride, ride, ride, ride],
         [EMPTY, bass_clip("A", a, WALK), bass_clip("B", b, WALK),
          bass_clip("A", a, WALK), bass_clip("B", b, WALK)],
         [EMPTY, rhodes(a), rhodes(b)]])


def backing_two_five_one(presets):
    """ii–V–I loops, 120, four bars each: C, F and B♭ major, C minor.
    Walking bass, brushes, a piano's shells on 1 and the & of 2."""
    keys = {"C": ["Dm7", "G7", "Cmaj7", "Cmaj7"], "F": ["Gm7", "C7", "Fmaj7", "Fmaj7"],
            "B♭": ["Cm7", "F7", "Bbmaj7", "Bbmaj7"], "C minor": ["Dm7b5", "G7", "Cm6", "Cm6"]}
    brushes = clip("Brushes", 1, drums(
        swirl=(40, "q.......q......."), tap=(38, "....o.......o..."),
        ride=(51, "g...g.q.g...g.q."), pedal=(44, "....o.......o..."),
        kick=(36, "q...............")), swing8=SWING)
    basses = [bass_clip(label, changes, WALK) for label, changes in keys.items()]
    pianos = [clip(f"Piano: {names(changes)}", 4, comp(changes, [(0, 4), (6, 2)], 62), swing8=SWING)
              for changes in keys.values()]
    return backing(
        "backing-two-five-one", "ii–V–I Jazz in four keys",
        [kit(presets, "120.0.41", reverb_send=20),
         voice(presets, "house-piano", "87.66.27", effect=NONE, chorus_send=0, reverb_send=10),  # Ac Bass 2
         voice(presets, "house-piano", "87.73.6", effect=NONE, level=60, chorus_send=0),  # Mellow Grand
         voice(presets, "house-piano", "87.65.86", keys=True, chorus_send=0, reverb_send=30)],
        keyboard(presets, "house-piano", 120),
        ["C major", "F major", "B♭ major", "C minor",
         "C, no piano", "F, no piano", "B♭, no piano", "C minor, no piano"],
        [[brushes] * 8, basses + copy.deepcopy(basses), pianos])


def backing_bossa(presets):
    """Bossa nova, 130, straight eighths: Am7 D7 Dm7 G7 Cmaj7, the side
    stick's bossa clave, the bass on roots and fifths below, a nylon guitar
    in one scene."""
    changes = ["Am7", "Am7", "D7", "D7", "Dm7", "G7", "Cmaj7", "Cmaj7"]
    groove = clip("Bossa", 2, drums(
        stick=(37, "x..x..x...x..x.. ..x...x...x..x.."),
        kick=(36, "x.....x.x.....x. x.....x.x.....x."),
        hat=(42, "o.g.o.g.o.g.o.g. o.g.o.g.o.g.o.g.")))
    root_fifth = [[(0, "r", 6), (6, "5d", 2), (8, "5d", 6), (14, "r", 2)]]
    guitar = clip(f"Guitar: {names(changes)}", 8, comp(changes, [(0, 3), (6, 2), (10, 3)], 60))
    bass = bass_clip("Bossa", changes, root_fifth)
    return backing(
        "backing-bossa-nova", "Bossa Nova in C",
        [kit(presets, "86.64.3", reverb_send=15),
         voice(presets, "house-piano", "87.66.50", effect=NONE, chorus_send=0, reverb_send=10, level=127),  # Snug Bass, full (30 Dec, the user's)
         voice(presets, "house-piano", "87.65.112", effect=NONE, chorus_send=0, reverb_send=20, level=60),
         voice(presets, "house-piano", "87.67.113", keys=True, chorus_send=0, reverb_send=30)],
        keyboard(presets, "house-piano", 130),
        ["Intro", "Groove", "With guitar", "Break"],
        [[groove, groove, groove], [EMPTY, bass, "same", "same"], [EMPTY, EMPTY, guitar, "same"]])


def backing_neo_soul(presets):
    """Neo-soul, 85: E♭maj7 Dm7 Cm7 F7, the sixteenths swung a triplet's
    (2 ticks; 4 sounded "a bit off"), the snare a tick late, a fretless bass, a Rhodes holding the chords in one scene."""
    changes = ["Ebmaj7", "Dm7", "Cm7", "F7"]
    groove = clip("Laid back", 2, drums(
        kick=(36, "x......x..x..... x......x.x......"),
        snare=(38, "....x.......x... ....x.......x.g.", 1),
        hat=(42, "o.gqo.gqo.gqo.gq o.gqo.gqo.gqo.gq")), swing=2)
    figure = [[(0, "r", 5), (6, "8", 1), (7, "7", 2), (10, "5", 3), (14, "approach", 2)],
              [(0, "r", 6), (7, "5", 2), (10, "8", 2), (13, "5", 1), (14, "approach", 2)]]
    rhodes = clip(f"Rhodes: {names(changes)}", 4, comp(changes, [(0, 14)], 60), swing=2)
    return backing(
        "backing-neo-soul", "Neo-Soul in B♭",
        [kit(presets, "86.64.4", reverb_send=15),
         voice(presets, "house-piano", "87.66.40", effect=NONE, chorus_send=0, reverb_send=10),
         part(presets, "dreamy-rhodes", effect=NONE, level=55),
         voice(presets, "house-piano", "87.64.49", keys=True, chorus_send=20, reverb_send=30)],
        keyboard(presets, "house-piano", 85),
        ["Intro", "Groove", "With Rhodes", "Break"],
        [[groove, groove, groove],
         [EMPTY, bass_clip("Neo-soul", changes, figure, swing=2), "same", "same"],
         [EMPTY, EMPTY, rhodes, "same"]])


def backing_deep_house(presets):
    """Deep house, 122: Am9 and Dm9, two bars each, the bass and the chords
    on the offbeat eighths, straight (only the shaker swings). Round and soft
    as Larry Heard's (the FM bass, the house stab and open hats sounded "not
    very deep house and a bit rough"): Soft SynBass, a Wurly's ninths (the
    Rhodes was in five other tracks), Dance Kit 1's clap and hats quiet, a
    rim on the offbeats; the house stab on the keys."""
    changes = ["Am7", "Am7", "Dm7", "Dm7"]
    groove = clip("Beat", 1, drums(
        kick=(36, "o...o...o...o..."), clap=(39, "....g.......g..."),
        closed=(42, "..q...q...q...q."), opened=(46, "..............q."),
        rim=(37, "......q.......q."), shaker=(82, "qqqqqqqqqqqqqqqq")), swing=2)
    intro = clip("Kick and shaker", 1, drums(
        kick=(36, "x...x...x...x..."), shaker=(82, "qgqgqgqgqgqgqgqg")), swing=2)
    figure = [[(2, "r", 3), (6, "r", 2), (10, "r", 3), (14, "8", 2)]]
    chords_ = clip(f"Wurly: {names(changes)}", 4, comp(changes, [(0, 8), (10, 6)], 54))
    keys = keyboard(presets, "dreamy-rhodes", 122)
    effect(keys, "effect-1", COMPRESSOR, reverb=10, slots={0: 20, 1: 50, 2: 6, 3: 15, 4: 15, 5: 127})  # the drums glued
    fx(keys, "effect-2", CHORUS, {10: 30}, reverb=50)  # a gentle chorus on the Wurly, not its own tremolo
    room(keys, 5, 72, 40)  # a hall
    effect(keys, "keyboard-effect", SUPER_FILTER, DJ_FILTER, pad=SWEEP_DOWN)
    return backing(
        "backing-deep-house", "Deep House in A minor",
        [part(presets, "909-kit-rebuilt", effect=EFFECT_1, reverb_send=20),
         voice(presets, "house-piano", "87.66.95", effect=NONE, chorus_send=0, reverb_send=0, cutoff=-12),
         voice(presets, "house-piano", "87.64.83", effect=EFFECT_2, chorus_send=0, reverb_send=30, level=70, pan=52),
         part(presets, "deep-house-chord", keys=True, effect=NONE, pan=76)],
        keys,
        ["Intro", "Groove", "With Wurly", "Break"],
        [[intro, groove, groove, intro],
         [EMPTY, bass_clip("Deep", changes, figure), "same", "same"],
         [EMPTY, EMPTY, chords_, "same"]])


def backing_techno(presets):
    """Acid techno, 130, F minor: one chord, an acid line, a driving 909,
    strings held in one scene (named Techno until Detroit and Berlin came)."""
    F = 41  # F2
    line = [  # (step, semitones above F2 or None for a rest, velocity) for two bars
        "0 0 12 0 . 0 15 0 0 12 0 10 . 0 12 7",
        "0 0 12 0 . 0 15 0 0 12 0 10 . 12 15 17",
    ]
    acid = []
    for bar, row in enumerate(line):
        for step, cell in enumerate(row.split()):
            if cell != ".":
                acid.append((bar * 16 + step, [F + int(cell)], 1, 110 if step % 4 == 0 else 90))
    beat = clip("Beat", 1, drums(
        kick=(36, "x...x...x...x..."), clap=(39, "....o.......o..."),
        closed=(42, "gqxqgqxqgqxqgqxq"), opened=(46, "..o...o...o...o.")))
    hats = clip("Hats", 1, drums(closed=(42, "gqxqgqxqgqxqgqxq"), opened=(46, "..o...o...o...o.")))
    intro = clip("Kick and hats", 1, drums(kick=(36, "x...x...x...x..."), closed=(42, "gqxqgqxqgqxqgqxq")))
    strings = clip("Strings: Fm", 4, [(0, [53, 56, 60], 64, 60)])
    return backing(
        "backing-techno", "Acid Techno in F minor",
        [part(presets, "909-kit-rebuilt", effect=NONE, reverb_send=15),
         part(presets, "acid-line", effect=NONE),
         part(presets, "detroit-strings", effect=NONE, level=45),
         part(presets, "rave-stab", keys=True)],
        keyboard(presets, "rave-stab", 130),
        ["Intro", "Groove", "Full", "Break", "Back in"],
        [[intro, beat, beat, hats, beat],
         [EMPTY, clip("Acid: Fm", 2, acid, length_ticks=5), "same", "same", "same"],
         [EMPTY, EMPTY, strings, "same"]])


def backing_trance(presets):
    """Trance, 138, A minor: Am F C G a bar each, the bass rolling off the
    kick, a pad in some scenes, a build without the kick."""
    changes = ["Am7", "F", "C", "G"]
    roots = [33, 29, 36, 31]  # A1 F1 C2 G1
    rolling = [(bar * 16 + beat * 4 + off, [root + 12], 1, 100 if off == 2 else 85)
               for bar, root in enumerate(roots) for beat in range(4) for off in (2, 3)]
    pads = [[57, 60, 64], [57, 60, 65], [55, 60, 64], [55, 59, 62]]
    beat = clip("Beat", 1, drums(
        kick=(36, "x...x...x...x..."), clap=(39, "....x.......x..."),
        opened=(46, "..o...o...o...o."), closed=(42, "g.q.g.q.g.q.g.q.")))
    build = clip("No kick", 1, drums(
        clap=(39, "....x.......x..."), opened=(46, "..o...o...o...o."), closed=(42, "gqgqgqgqgqgqgqgq")))
    intro = clip("Kick and hats", 1, drums(kick=(36, "x...x...x...x..."), opened=(46, "..o...o...o...o.")))
    return backing(
        "backing-trance", "Trance in A minor",
        [part(presets, "edm-kit-1-whole", effect=NONE, reverb_send=20),
         voice(presets, "house-piano", "87.66.96", effect=NONE, chorus_send=0, reverb_send=5),
         part(presets, "gated-trance-pad", effect=NONE, level=50),
         part(presets, "supersaw-lead", keys=True)],
        keyboard(presets, "supersaw-lead", 138),
        ["Intro", "Groove", "Full", "Break", "Build", "Back in"],
        [[intro, beat, beat, EMPTY, build, beat],
         [EMPTY, clip("Bass: Am F C G", 4, rolling), "same", EMPTY, "same", "same"],
         [EMPTY, EMPTY, clip("Pad: Am F C G", 4, [(bar * 16, notes, 16, 60) for bar, notes in enumerate(pads)]),
          "same", EMPTY, "same"]])


def backing_synthwave(presets):
    """Synthwave, 100, A minor: Am F C G two bars each, the bass in eighths
    jumping the octave, a big snare on 2 and 4, a pad in some scenes."""
    roots = [33, 29, 36, 31]
    bass = [(bar * 16 + step, [roots[bar // 2] + (12 if step % 4 else 0)], 2, 100 if step % 4 == 0 else 85)
            for bar in range(8) for step in range(0, 16, 2)]
    pads = [[57, 60, 64], [57, 60, 65], [55, 60, 64], [55, 59, 62]]
    beat = clip("Beat", 1, drums(
        kick=(36, "x.......x.x....."), snare=(38, "....X.......X..."), closed=(42, "o.g.o.g.o.g.o.g.")))
    intro = clip("Hats", 1, drums(closed=(42, "o.g.o.g.o.g.o.g."), kick=(36, "x.......x.......")))
    return backing(
        "backing-synthwave", "Synthwave in A minor",
        [kit(presets, "86.64.6", reverb_send=30),
         part(presets, "moog-bass", effect=NONE),
         part(presets, "warbly-tape-pad", effect=NONE, level=50),
         part(presets, "model-lead", keys=True)],
        keyboard(presets, "model-lead", 100),
        ["Intro", "Groove", "Full", "Break", "Back in"],
        [[intro, beat, beat, EMPTY, beat],
         [EMPTY, clip("Bass: Am F C G", 8, bass), "same", EMPTY, "same"],
         [EMPTY, EMPTY, clip("Pad: Am F C G", 8, [(bar * 32, notes, 32, 60) for bar, notes in enumerate(pads)]),
          "same", "same"]])


def backing_boom_bap(presets):
    """Boom bap hip hop, 90: Cm9 and A♭maj7, two bars each, a dusty
    HipHop Kit, a finger bass, a Rhodes held in one scene. The kick and
    bass on the beat and its halves (on swung sixteenths they sounded "a
    bit off"); only the hats' sixteenths swing, as an MPC's."""
    changes = ["Cm7", "Cm7", "Abmaj7", "Abmaj7"]
    groove = clip("Boom bap", 2, drums(
        kick=(36, "x.....x...x..... x.x.......x....."),
        snare=(38, "....X.......X... ....X.......X..."),
        hat=(42, "o.g.o.g.o.g.o.gq o.g.o.g.o.g.o.g.")), swing=2)
    figure = [[(0, "r", 6), (6, "r", 2), (10, "5", 3), (14, "approach", 2)],
              [(0, "r", 2), (2, "r", 2), (6, "8", 2), (10, "7", 2), (14, "approach", 2)]]
    rhodes = clip(f"Rhodes: {names(changes)}", 4, comp(changes, [(0, 15)], 60))
    return backing(
        "backing-boom-bap", "Boom Bap in C minor",
        [kit(presets, "86.64.4", reverb_send=10),
         voice(presets, "house-piano", "87.66.34", effect=NONE, chorus_send=0, reverb_send=5),
         part(presets, "dreamy-rhodes", effect=NONE, level=55),
         voice(presets, "house-piano", "87.67.117", keys=True, chorus_send=0, reverb_send=30)],
        keyboard(presets, "house-piano", 90),
        ["Intro", "Groove", "With Rhodes", "Break"],
        [[groove, groove, groove],
         [EMPTY, bass_clip("Boom bap", changes, figure), "same", "same"],
         [EMPTY, EMPTY, rhodes, "same"]])


def backing_trap(presets):
    """Trap, 140 in half time: Fm Fm D♭ C, the 808 Kit's kick, a clap on
    the third beat, hats in sixteenths with rolls in thirty-seconds, a sub
    bass on the kicks, DarknessSide's pad in one scene."""
    changes = ["Fm7", "Fm7", "Dbmaj7", "C7"]
    hats = [(step, [42], 1, 80 if step % 4 == 0 else 55) for step in range(32)]
    rolls = [(step, [42], 1, 50, 3) for step in (14, 15, 30, 31)]  # a 32nd after each
    beat = drums(kick=(36, "x......x..x..... x.......x.x...x."), clap=(39, "........x....... ........x......."))
    groove = clip("Half time", 2, beat + hats + rolls, length_ticks=2)
    intro = clip("Hats", 2, hats + rolls, length_ticks=2)
    figure = [[(0, "r", 6), (7, "r", 3), (10, "8", 4)],
              [(0, "r", 8), (8, "5d", 2), (10, "r", 2), (14, "8", 2)]]
    pad = clip(f"Pad: {names(changes)}", 4, comp(changes, [(0, 16)], 55, voicing=triad))
    return backing(
        "backing-trap", "Trap in F minor",
        [part(presets, "808-kit-whole", effect=NONE, reverb_send=10),
         voice(presets, "house-piano", "87.67.1", effect=NONE, chorus_send=0, reverb_send=0),
         voice(presets, "house-piano", "87.71.35", effect=NONE, chorus_send=0, reverb_send=40, level=50),
         voice(presets, "house-piano", "87.73.30", keys=True, chorus_send=0, reverb_send=40)],  # the GO:KEYS's own flute
        keyboard(presets, "house-piano", 140),
        ["Intro", "Groove", "With pad", "Break"],
        [[intro, groove, groove, intro],
         [EMPTY, bass_clip("808", changes, figure), "same", EMPTY],
         [pad, EMPTY, pad, "same"]])


def backing_funk(presets):
    """Funk, 105: one chord, E9, and a bridge on A9, as James Brown's band
    did; ghost notes on the snare, a slap bass, a funk guitar's sixteenth
    scratches, a break with drums alone."""
    vamp, bridge = ["E7"] * 2, ["A7"] * 2
    groove = clip("Groove", 2, drums(
        kick=(36, "x.x.......x..x.. x.x.......x....."),
        snare=(38, "....X..g.g..X..g ....X..g.g..X.g."),
        hat=(42, "xgxgxgxgxgogxgxg xgxgxgxgxgxgxgog")))
    figure = [[(0, "r", 2), (3, "r", 1), (6, "8", 1), (7, "7", 1), (10, "r", 2), (13, "5", 1), (14, "8", 1)],
              [(0, "r", 2), (3, "r", 1), (6, "8", 1), (8, "5", 2), (11, "7", 1), (14, "8", 1), (15, "5", 1)]]
    scratch = [(2, 1), (6, 1), (7, 1), (10, 1), (14, 1)]
    guitar = lambda changes: clip(f"Guitar: {names(changes)}", 2, comp(changes, scratch, 75))  # noqa: E731
    return backing(
        "backing-funk", "Funk in E",
        [kit(presets, "86.64.1", reverb_send=10),
         voice(presets, "house-piano", "87.66.53", effect=NONE, chorus_send=0, reverb_send=0),
         voice(presets, "house-piano", "87.66.1", effect=NONE, chorus_send=0, reverb_send=10, level=65),
         voice(presets, "house-piano", "87.68.25", keys=True, chorus_send=0, reverb_send=25)],
        keyboard(presets, "house-piano", 105),
        ["Intro", "Groove: E9", "With guitar", "Bridge: A9", "Break", "Back in"],
        [[groove, groove, groove, groove, groove, groove],
         [EMPTY, bass_clip("Vamp", vamp, figure), "same", bass_clip("Bridge", bridge, figure), EMPTY,
          bass_clip("Vamp", vamp, figure)],
         [EMPTY, EMPTY, guitar(vamp), guitar(bridge), EMPTY, guitar(vamp)]])


def backing_disco_funk(presets):
    """Disco funk, 118: Am7 and D7, a bar each, four on the floor with open
    hats off the beat, FingerMaster jumping octaves, a muted guitar's
    offbeats, Full Strings held in one scene."""
    changes = ["Am7", "D7"]
    groove = clip("Disco", 1, drums(
        kick=(36, "x...x...x...x..."), snare=(38, "....x.......x..."),
        opened=(46, "..o...o...o...o."), hat=(42, "g.g.g.g.g.g.g.g."), tambourine=(54, "....g.......g...")))
    intro = clip("Kick and hats", 1, drums(kick=(36, "x...x...x...x..."), opened=(46, "..o...o...o...o.")))
    octaves = [[(step, "r" if step % 4 == 0 else "8", 2) for step in range(0, 16, 2)]]
    guitar = clip(f"Guitar: {names(changes)}", 2, comp(changes, [(2, 1), (6, 1), (10, 1), (14, 1)], 70))
    strings = clip(f"Strings: {names(changes)}", 2, comp(changes, [(0, 16)], 55, voicing=triad))
    return backing(
        "backing-disco-funk", "Disco Funk in A minor",
        [kit(presets, "86.64.1", reverb_send=15),
         voice(presets, "house-piano", "87.66.32", effect=NONE, chorus_send=0, reverb_send=5),
         voice(presets, "house-piano", "121.0.29", effect=NONE, chorus_send=0, reverb_send=10, level=60),
         voice(presets, "house-piano", "87.67.51", effect=NONE, chorus_send=0, reverb_send=40, level=45),
         voice(presets, "house-piano", "87.67.100", keys=True, chorus_send=0, reverb_send=25)],
        keyboard(presets, "house-piano", 118),
        ["Intro", "Groove", "With guitar", "Full", "Break"],
        [[intro, groove, groove, groove, intro],
         [EMPTY, bass_clip("Disco", changes, octaves), "same", "same", EMPTY],
         [EMPTY, EMPTY, guitar, "same", "same"],
         [EMPTY, EMPTY, EMPTY, strings, "same"]])


def power(name):
    """A power chord: root, fifth and octave, the root from E2 up."""
    pc, _ = chord(name)
    root = 40 + (pc - 40) % 12
    return [root, root + 7, root + 12]


def backing_reggae(presets):
    """Reggae one drop, 75: Am and D, a bar each; kick and side stick
    together on the third beat only, the bass leaving the one to the drop,
    Clavi 1's skank on two and four (the muted guitar is Disco Funk's), an
    organ's bubble in one scene."""
    changes = ["Am7", "D7"]
    drop = clip("One drop", 1, drums(
        kick=(36, "........x......."), stick=(37, "........x......."),
        hat=(42, "o.g.o.g.o.g.o.g.")))
    # The bass on the one and round the drop, a bar a chord (it began on the
    # second sixteenth, swung, "odd").
    figure = [[(0, "r", 4), (6, "r", 1), (7, "3", 1), (8, "5", 4), (14, "approach", 2)]]
    skank = clip(f"Skank: {names(changes)}", 2, comp(changes, [(4, 1), (12, 1)], 80, voicing=triad))
    bubble = clip(f"Organ: {names(changes)}", 2, comp(changes, [(2, 1), (6, 1), (10, 1), (14, 1)], 55, voicing=triad))
    keys = keyboard(presets, "femme-organ", 75)
    effect(keys, "effect-1", DELAY, reverb=60, slots={  # dub echoes on the skank: a dotted eighth, a quarter
        1: TIME("1/4"), 4: TIME("1/4"), 9: 69, 10: 17, 11: 15, 12: 15,
        13: 15, 14: 127}, pad=[(1, 30), (2, 40)])  # the red pad: more feedback and echo, a dub throw
    effect(keys, "effect-2", reverb=40)  # R&B Organ 1's own effect
    room(keys, 3, 70, 50)  # a stage
    return backing(
        "backing-reggae", "Reggae in A minor",
        [kit(presets, "86.64.1", reverb_send=20),
         voice(presets, "house-piano", "87.66.34", effect=NONE, chorus_send=0, reverb_send=0),
         voice(presets, "house-piano", "87.65.33", effect=EFFECT_1, chorus_send=0, reverb_send=20, level=65, pan=44),
         voice(presets, "house-piano", "87.65.14", effect=EFFECT_2, chorus_send=0, reverb_send=20, level=50, pan=84),
         part(presets, "femme-organ", keys=True, effect=NONE)],
        keys,
        ["Intro", "Groove", "With organ", "Dub (drums and bass)"],
        [[drop, drop, drop, drop],
         [EMPTY, bass_clip("One drop", changes, figure), "same", "same"],
         [skank, skank, "same"],
         [EMPTY, EMPTY, bubble]])


def backing_reggaeton(presets):
    """Reggaeton, 95: Am F C G, a bar each, the dembow (kick on every beat,
    the snare's 3-3-2 against it), Low Bass with the snare, JUNO SteelDr
    playing the chords in the snare's rhythm in one scene (it had Trap's
    sub and pad)."""
    changes = ["Am7", "F", "C", "G"]
    dembow = clip("Dembow", 1, drums(
        kick=(36, "x...x...x...x..."), snare=(38, "...x..x....x..x."),
        hat=(42, "o.g.o.g.o.g.o.g.")))
    intro = clip("Hats", 1, drums(hat=(42, "o.g.o.g.o.g.o.g."), snare=(38, "...x..x....x..x.")))
    figure = [[(0, "r", 3), (3, "r", 2), (6, "5", 2), (8, "r", 3), (11, "r", 2), (14, "5", 2)]]
    pad = clip(f"Steel drums: {names(changes)}", 4,
               comp(changes, [(0, 2), (3, 2), (6, 2), (8, 2), (11, 2), (14, 2)], 66, voicing=triad))
    return backing(
        "backing-reggaeton", "Reggaeton in A minor",
        [part(presets, "808-kit-whole", effect=NONE, reverb_send=10),
         voice(presets, "house-piano", "87.66.56", effect=NONE, chorus_send=0, reverb_send=0),
         voice(presets, "house-piano", "87.65.95", effect=NONE, chorus_send=0, reverb_send=30, level=60),
         voice(presets, "house-piano", "87.65.89", keys=True, chorus_send=0, reverb_send=30)],
        keyboard(presets, "house-piano", 95),
        ["Intro", "Groove", "With steel drums", "Break"],
        [[intro, dembow, dembow, intro],
         [EMPTY, bass_clip("Dembow", changes, figure), "same", EMPTY],
         [EMPTY, EMPTY, pad, "same"]])


def backing_blues(presets):
    """An 8-bar blues shuffle in A, 100: A7 E7 D7 D7 A7 E7 A7 E7 (the form of
    "Key to the Highway"), a boogie bass in swung eighths, the shuffle on
    the hats, a piano's shells now and then; a blues harp on the keys."""
    changes = ["A7", "E7", "D7", "D7", "A7", "E7", "A7", "E7"]
    shuffle = clip("Shuffle", 1, drums(
        kick=(36, "x.......x......."), snare=(38, "....x.......x..."),
        hat=(42, "x.g.x.g.x.g.x.g.")), swing8=SWING)
    boogie = [[(0, "r", 2), (2, "3", 2), (4, "5", 2), (6, "6", 2), (8, "7", 2), (10, "6", 2), (12, "5", 2), (14, "3", 2)]]
    piano = clip(f"Piano: {names(changes)}", 8,
                 [hit for hit in comp(changes, [(4, 2), (14, 2)], 62) if hit[0] // 16 % 2 == 0], swing8=SWING)
    return backing(
        "backing-blues-shuffle", "Blues Shuffle in A",
        [kit(presets, "120.0.9", reverb_send=15),
         voice(presets, "house-piano", "87.66.34", effect=NONE, chorus_send=0, reverb_send=5),
         part(presets, "house-piano", effect=NONE, level=60, chorus_send=0),
         voice(presets, "house-piano", "87.65.105", keys=True, chorus_send=0, reverb_send=25)],
        keyboard(presets, "house-piano", 100),
        ["Intro", "Groove", "With piano", "Break"],
        [[shuffle, shuffle, shuffle, shuffle],
         [EMPTY, bass_clip("8-bar blues", changes, boogie, swing8=SWING), "same", EMPTY],
         [EMPTY, EMPTY, piano, "same"]])


def backing_motown(presets):
    """Motown soul, 110: C Am F G, a bar each, a tambourine on every beat,
    loudest on the backbeat, a busy melodic bass on a P-Bass (James
    Jamerson's), from A1 up (below sounded "too low, odd"); the piano on
    every beat, as the Funk Brothers' piano and guitar drove it, and vibes
    holding the chords quietly. Chops on two and four alone sounded "more
    like ska" (29 Dec)."""
    changes = ["C", "Am7", "F", "G"]
    groove = clip("Motown", 1, drums(
        kick=(36, "x.....x.x......."), snare=(38, "....X.......X..."),
        tambourine=(54, "g...x...g...x..."), hat=(42, "g.g.g.g.g.g.g.g.")))
    figure = [[(0, "r", 3), (3, "8", 1), (4, "5", 2), (6, "r", 2), (8, "3", 2), (10, "5", 2), (12, "6", 2),
               (14, "approach", 2)]]
    chops = clip(f"Piano: {names(changes)}", 4,
                 comp(changes, [(0, 3), (4, 3), (8, 3), (12, 3)], 68, voicing=triad))
    vibes = clip(f"Vibes: {names(changes)}", 4,
                 [(step, [n + 12 for n in notes], length, 48)
                  for step, notes, length, _ in comp(changes, [(0, 16)], 60, voicing=triad)])
    bass = bass_line(changes, figure)
    bass = [(step, [n + 12 if n < 33 else n for n in notes], length, velocity)
            for step, notes, length, velocity in bass]
    return backing(
        "backing-motown", "Motown in C",
        [kit(presets, "86.64.1", reverb_send=20),
         voice(presets, "house-piano", "87.66.42", effect=NONE, chorus_send=0, reverb_send=5),
         part(presets, "house-piano", effect=NONE, level=60, chorus_send=0),
         voice(presets, "house-piano", "87.65.86", effect=NONE, chorus_send=0, reverb_send=30, level=50),
         voice(presets, "house-piano", "87.67.101", keys=True, chorus_send=0, reverb_send=25)],
        keyboard(presets, "house-piano", 110),
        ["Intro", "Groove", "With piano", "Break"],
        [[groove, groove, groove, groove],
         [EMPTY, clip(f"Motown: {names(changes)}", 4, bass), "same", EMPTY],
         [EMPTY, EMPTY, chops, "same"],
         [EMPTY, EMPTY, vibes, "same"]])


def backing_rock(presets):
    """Rock, 120: E G A A, a bar each, the Rock Kit with a crash at the top,
    the bass in straight eighths on the root, power chords in one scene; a
    distorted guitar on the keys."""
    changes = ["E", "G", "A", "A"]
    beat = clip("Rock", 4, drums(
        kick=(36, "x.....x.x....... x.....x.x....... x.....x.x....... x.....x.x.x....."),
        snare=(38, "....X.......X... ....X.......X... ....X.......X... ....X.......X.XX"),
        hat=(42, "x.o.x.o.x.o.x.o. x.o.x.o.x.o.x.o. x.o.x.o.x.o.x.o. x.o.x.o.x.o.x.o."),
        crash=(49, "o............... ................ ................ ................")))
    eighths = [[(step, "r", 2) for step in range(0, 16, 2)]]
    guitar = clip(f"Guitar: {names(changes)}", 4, comp(changes, [(0, 6), (6, 2), (8, 6), (14, 2)], 85, voicing=power))
    return backing(
        "backing-rock", "Rock in E",
        [kit(presets, "86.64.2", reverb_send=15),
         voice(presets, "house-piano", "87.66.35", effect=NONE, chorus_send=0, reverb_send=0),
         voice(presets, "house-piano", "87.66.17", effect=NONE, chorus_send=0, reverb_send=10, level=60),
         voice(presets, "house-piano", "87.66.22", keys=True, chorus_send=0, reverb_send=20)],
        keyboard(presets, "house-piano", 120),
        ["Intro", "Groove", "With guitar", "Break"],
        [[beat, beat, beat, beat],
         [EMPTY, bass_clip("Rock", changes, eighths), "same", EMPTY],
         [EMPTY, EMPTY, guitar, "same"]])


# Jazz, after the players ----------------------------------------------------
# Each takes a band's or a drummer's feel, never a tune's melody or bass line.

TRIPLET = BEAT // 3  # a triplet eighth: 8 ticks


def cell(index):
    """(step, ticks late) of the triplet eighth `index`, 12 a bar."""
    ticks = index * TRIPLET
    return ticks // STEP, ticks % STEP


def triplets(**lines):
    """Drum lines in triplet eighths, 12 cells a bar: name=(key, grid)."""
    notes = []
    for key, pattern in lines.values():
        for index, velocity in steps(pattern):
            step, late = cell(index)
            notes.append((step, [key], 1, velocity, late))
    return notes


def jazz_parts(presets, sound, keys_sound, bass, piano="87.64.1", chords=None):
    """A kit, a bass, a piano (or `chords`) and a solo sound on the keys;
    each track its own bass and piano (30 Dec: "a band each first"; the
    uprights for the most acoustic, electric where it fits)."""
    return [kit(presets, sound, reverb_send=20),
            voice(presets, "house-piano", bass, effect=NONE, chorus_send=0, reverb_send=10),
            chords or voice(presets, "house-piano", piano, effect=NONE, level=60, chorus_send=0),
            voice(presets, "house-piano", keys_sound, keys=True, chorus_send=0, reverb_send=30)]


def backing_hard_bop(presets):
    """Hard bop, 130, after Art Blakey's Jazz Messengers: an 8-bar minor
    blues in F, the hi-hat hard on two and four, the ride swung, the snare
    comping, and a quiet triplet pickup into the top of each eight bars,
    where a crash and the bass drum land. Walking bass, a piano's shells on the
    Charleston in one scene; a trumpet on the keys."""
    changes = ["Fm7", "Bbm7", "Fm7", "Fm7", "Db7", "C7", "Fm7", "C7"]
    silent = "." * 16
    comping = ["................", "..........g.....", "......g.........", "................",
               "..........g...q.", "......g.........", "..g.............", silent]
    drums_ = clip("Messengers", 8, drums(
        ride=(51, "x...x...x...x..." * 8), skip=(51, "......g.......g." * 8, SWING),
        hat=(44, "....X.......X..." * 8), kick=(36, "q...q...q...q..." * 7 + "q...q..........."),
        comp=(38, "".join(comping), SWING),
        # A triplet pickup on beat four, quiet (a written-out press roll
        # sounded "forced and too strong and robotic").
        pick1=(38, silent * 7 + "............g..."), pick2=(38, silent * 7 + ".............g..", 2),
        pick3=(38, silent * 7 + "..............o.", 4),
        crash=(49, "x" + "." * 127), bomb=(36, "o" + "." * 127)))
    piano = clip(f"Piano: {names(changes)}", 8, comp(changes, [(0, 5), (6, 2)], 62), swing8=SWING)
    return backing(
        "backing-hard-bop", "Hard Bop Shuffle in F minor",
        jazz_parts(presets, "120.0.33", "121.1.57", "87.66.26", "87.64.37"),
        keyboard(presets, "house-piano", 130),
        ["Intro", "Groove", "With piano", "Break"],
        [[drums_] * 4, [EMPTY, bass_clip("Minor blues", changes, WALK), "same", EMPTY],
         [EMPTY, EMPTY, piano, "same"]])


def backing_coltrane_pedal(presets):
    """A pedal point, 112, after the Coltrane quartet: the bass holds the
    low F (then A♭) while a piano's fourths (as McCoy Tyner's) move above
    it, the drums in triplets, as Elvin Jones's 6/8 over four; a soprano
    sax on the keys."""
    kit_ = clip("Elvin", 2, triplets(
        ride=(51, "x.gx.gx.gx.g x.gxggx.gx.g"),
        hat=(44, "...o.....o.. ...o.....o.."),
        snare=(38, "..q..g.q...g q..g..q.gg.q"),
        kick=(36, "q.....q..... q........q..")))

    def at(index, notes, length, velocity):
        step, late = cell(index)
        return (step, notes, length, velocity, late)

    def pedal(shift, label):
        root = low(5 + shift)
        return clip(f"Pedal: {label}", 2, [
            at(0, [root], 10, 105), at(9, [root], 2, 85), at(11, [root + 7], 1, 80),
            at(12, [root], 8, 105), at(18, [root + 12], 2, 80), at(21, [root + 7], 2, 85),
            at(23, [root], 1, 80)])

    fourths = [[55, 60, 65], [58, 63, 68], [60, 65, 70], [58, 63, 68]]  # G C F, B♭ E♭ A♭, C F B♭

    def piano(shift, label):
        hits = []
        for bar, chord_ in enumerate(fourths):
            notes = [n + shift for n in chord_]
            hits += [at(bar * 12, notes, 4, 70), at(bar * 12 + 5, notes, 2, 60)]
        return clip(f"Piano: fourths over {label}", 4, hits)

    return backing(
        "backing-coltrane-pedal", "Spiritual Jazz Pedal in F",
        jazz_parts(presets, "120.0.33", "87.68.27", "87.66.30", "87.64.24"),
        keyboard(presets, "house-piano", 112),
        ["Intro", "Pedal on F", "With piano", "Pedal on A♭", "Back to F"],
        [[kit_] * 5,
         [EMPTY, pedal(0, "F"), "same", pedal(3, "A♭"), pedal(0, "F")],
         [EMPTY, EMPTY, piano(0, "F"), piano(3, "A♭"), piano(0, "F")]])


def backing_poinciana(presets):
    """A rolling groove, 120, after Ahmad Jamal's trio with Vernel Fournier:
    toms and a rim click turning under a straight cymbal, a bass of a few
    notes and a lot of space, the piano's chords sparse; a vibraphone on the
    keys."""
    changes = ["Fmaj7", "Fmaj7", "Gm7", "C7"]
    groove = clip("Rolling toms", 2, drums(
        cymbal=(51, "x.o.x.o.x.o.x.o. x.o.x.o.x.o.x.o."),
        rim=(37, "....o.......o... ....o.......o..."),
        kick=(36, "x.........x..... x.....x........."),
        floor=(43, "......o.o......g ......o...o.o..."),
        tom=(47, "..g.......g...g. ..g...........g."),
        hat=(44, "....g.......g... ....g.......g...")))
    figure = [[(0, "r", 8), (10, "5d", 2), (14, "r", 2)]]
    piano = clip(f"Piano: {names(changes)}", 4,
                 [hit for hit in comp(changes, [(0, 3), (14, 2)], 58) if hit[0] // 16 % 2 == 0])
    return backing(
        "backing-poinciana", "Tom-Tom Trio Groove in F",
        jazz_parts(presets, "120.0.33", "121.0.12", "87.73.38", "87.64.13"),
        keyboard(presets, "house-piano", 120),
        ["Intro", "Groove", "With piano", "Break"],
        [[groove] * 4, [EMPTY, bass_clip("Jamal", changes, figure), "same", EMPTY],
         [EMPTY, EMPTY, piano, "same"]])


def backing_brush_ballad(presets):
    """A ballad, 64, after the Bill Evans trio: brushes swirling, the bass
    in two (half notes), the piano's rootless chords held a bar; a breathy
    tenor on the keys."""
    changes = ["Fm7", "Bb7", "Ebmaj7", "Cm7", "Fm7", "Bb7", "Ebmaj7", "Ebmaj7"]
    brushes = clip("Brushes", 1, drums(
        swirl=(40, "g...g...g...g..."), tap=(38, "....o.......o.g."),
        pedal=(44, "....o.......o..."), kick=(36, "q...............")), swing8=SWING)
    two = [[(0, "r", 8), (8, "5", 8)], [(0, "r", 8), (8, "5", 4), (12, "approach", 4)]]
    piano = clip(f"Piano: {names(changes)}", 8, comp(changes, [(0, 10), (12, 4)], 52), swing8=SWING)
    return backing(
        "backing-brush-ballad", "Brush Ballad in E♭",
        jazz_parts(presets, "120.0.41", "87.68.31", "121.0.33", "87.64.15"),
        keyboard(presets, "house-piano", 64),
        ["Intro", "In two", "With piano", "Piano and brushes"],
        [[brushes] * 4, [EMPTY, bass_clip("Ballad", changes, two, swing8=SWING), "same", EMPTY],
         [EMPTY, EMPTY, piano, "same"]])


def backing_jazz_boogaloo(presets):
    """Jazz boogaloo, 120, after the Blue Note records of Lee Morgan and
    Horace Silver: straight eighths and a backbeat, a bass that repeats a
    bar, the piano's stabs off the beat; a tenor sax on the keys."""
    changes = ["F7", "F7", "Bb7", "F7"]
    groove = clip("Boogaloo", 1, drums(
        hat=(42, "x.o.x.o.x.o.x..."), open=(46, "..............o."),
        snare=(38, "....X.......X..."), kick=(36, "x.....x...x.....")))
    figure = [[(0, "r", 3), (3, "r", 1), (6, "5", 2), (8, "7", 2), (10, "8", 2), (14, "approach", 2)]]
    stabs = clip(f"Piano: {names(changes)}", 4, comp(changes, [(3, 1), (6, 2), (14, 2)], 70))
    return backing(
        "backing-jazz-boogaloo", "Jazz Boogaloo in F",
        jazz_parts(presets, "120.0.9", "87.68.33", "87.66.36", "87.73.4"),
        keyboard(presets, "house-piano", 120),
        ["Intro", "Groove", "With piano", "Break"],
        [[groove] * 4, [EMPTY, bass_clip("Boogaloo", changes, figure), "same", EMPTY],
         [EMPTY, EMPTY, stabs, "same"]])


def eighths(pattern):
    """A grid of eighths as sixteenths: "x.x" is "x...x."."""
    return "".join(c + ("." if c not in "| " else "") for c in pattern)


def backing_afro_cuban(presets):
    """Afro-Cuban jazz, 180, after Dizzy Gillespie and Machito: the 2-3
    clave, a cascara on the side stick, congas, the bass's tumbao (nothing
    on the one), a vibraphone's montuno (as Cal Tjader's: the piano was
    asked to be "a more interesting instrument"); a bridge that swings, with a walking
    bass. A trumpet on the keys."""
    latin, bridge = ["Cm7", "Cm7", "F7", "F7"], ["Fm7", "Bb7", "Ebmaj7", "Ebmaj7", "Dm7b5", "G7", "Cm7", "Cm7"]
    clave = (75, "....g...g....... g.....g.....g...")  # quiet: at 100 a "very loud click"
    congas = dict(slap=(62, "....x.......g... ....x.......g..."), open=(63, "............o.o. ............o.o."))
    percussion = clip("Clave and congas", 2, drums(clave=clave, **congas))
    groove = clip("Cascara", 2, drums(
        clave=clave, cascara=(37, eighths("o.g.og.g o.gg.g.g")),
        kick=(36, "............g... ......o.....g..."), **congas))
    swing = clip("Swing", 2, drums(
        ride=(51, "x...x.g.x...x.g. x...x.g.x...x.g."), pedal=(44, "....o.......o... ....o.......o..."),
        kick=(36, "q...q...q...q... q...q...q...q...")), swing8=SWING)
    tumbao = [[(6, "5", 6), (12, "8", 4)]]
    montuno = clip(f"Montuno: {names(latin)}", 4,
                   comp(latin, [(2, 1), (4, 1), (6, 2), (10, 1), (12, 1), (14, 2)], 66, voicing=triad))
    charleston = clip(f"Vibes: {names(bridge)}", 8, comp(bridge, [(0, 5), (6, 2)], 62), swing8=SWING)
    return backing(
        "backing-afro-cuban", "Afro-Cuban Jazz in C minor",
        jazz_parts(presets, "120.0.9", "121.0.57", "87.66.39", chords=voice(
            presets, "house-piano", "87.73.2", effect=NONE, chorus_send=0, reverb_send=25, level=70)),  # Bright Grand: the montuno a piano's
        keyboard(presets, "house-piano", 180),
        ["Intro", "Latin", "With montuno", "Swing bridge", "Latin out"],
        [[percussion, groove, groove, swing, groove],
         [EMPTY, bass_clip("Tumbao", latin, tumbao), "same", bass_clip("Bridge", bridge, WALK),
          bass_clip("Tumbao", latin, tumbao)],
         [EMPTY, EMPTY, montuno, charleston, copy.deepcopy(montuno)]])


def humanise(notes, seed, spread=8):
    """Hits as a player's: each one's velocity moved by up to `spread`, the
    same on every run (seeded). Never its time: a tick is 1/24 of a beat,
    and two ticks late put the organ "off the rhythm"."""
    rng = random.Random(seed)
    return [(step, pitches, length, max(1, min(127, velocity + rng.randint(-spread, spread))), *late)
            for step, pitches, length, velocity, *late in notes]


ORGAN_COMP = [  # a bar each: (step, length, smeared), as Jimmy Smith's comping, held
    # rather than stabbed (30 Dec: the slow organ "sounds a bit choppy"):
    # chords sustained over most of the bar, a smear into some
    [(0, 7, False), (10, 6, True)],
    [(0, 14, False)],                    # a held swell
    [(2, 6, True), (10, 6, False)],      # a push
    [(0, 8, False), (12, 3, True)],
    [(0, 15, True)],
    [(4, 5, False), (10, 5, True)],
    [(0, 8, True), (10, 6, False)],
    [(2, 14, True)],                     # the turnaround held
]


def organ_chord(name):
    """A blues organist's chord about middle C: a dominant's third, 13th,
    seventh and ninth (a close four), else the shell."""
    pc, quality = chord(name)
    if quality != "7":
        return shell(name)
    root = 48 + (pc - 48) % 12
    return sorted(n if n <= 72 else n - 12 for n in (root + 4, root + 9, root + 10, root + 14))


def organ_comp(changes, velocity=68):
    """`ORGAN_COMP` over the changes, a bar each; a smeared chord is slid
    into from the same chord a semitone below, a sixteenth before."""
    hits = []
    for bar, name in enumerate(changes):
        notes = organ_chord(name)
        for step, length, smeared in ORGAN_COMP[bar % len(ORGAN_COMP)]:
            at = bar * 16 + step
            if smeared:
                hits.append(((at - 1) % (len(changes) * 16), [n - 1 for n in notes], 1, velocity - 14))
            hits.append((at, notes, length, velocity - (8 if length == 1 else 0)))
    return hits


def backing_organ_soul_jazz(presets):
    """Organ soul jazz, 110, after Jimmy Smith: an 8-bar blues in B♭, a
    drawbar organ walking the bass (detached, as a left hand's) and another,
    on a slow rotary speaker, comping as Jimmy Smith did (13ths, smears
    from a semitone below, shouts, held chords), a bar each differing, the ride swung over four
    bars that differ; every hit's strength and time moved a little, as a
    player's (all of a bar alike sounded "robotic"), never its time. A jazz guitar on the
    keys (as Grant Green's, Wes Montgomery's)."""
    changes = ["Bb7", "Eb7", "Bb7", "G7", "C7", "F7", "Bb7", "F7"]
    groove = clip("Swing", 4, humanise(drums(
        ride=(51, "x...x.g.x...x.g." "x...x.g.x...x.o." "x...x.g.x...x.g." "x...x.g.x.g.x.g."),
        pedal=(44, "....o.......o..." * 4),
        snare=(38, "....g.......g..." "....g.....q.g..." "....g.......g.q." "....g...q...g.g."),
        kick=(36, "q.......q......." "q.......q.....g." "q.......q......." "q.....g.q.......")), 1), swing8=SWING)
    # FullDraw Slow: a rotary speaker's slow turn (StakDraw stood still, "robotic").
    organ = voice(presets, "house-piano", "87.73.19", effect=EFFECT_1, chorus_send=0, reverb_send=15, level=60,
                  pan=44)
    walk = [[(step, degree, 3) for step, degree, _ in figure] for figure in WALK]
    bass = clip(f"Organ blues: {names(changes)}", 8, humanise(bass_line(changes, walk), 2, spread=6),
                swing8=SWING)
    comping = clip(f"Organ: {names(changes)}", 8, humanise(organ_comp(changes), 3), swing8=SWING)
    keys = keyboard(presets, "house-piano", 110)
    effect(keys, "effect-1", ROTARY, SPIN, reverb=40, pad=[(1, 63)])  # a rotary, the red pad to fast
    effect(keys, "effect-2", reverb=50)  # the jazz guitar's own effect
    room(keys, 1, 60, 40)  # a small club
    return backing(
        "backing-organ-soul-jazz", "Organ Soul Jazz in B♭",
        [kit(presets, "120.0.9", reverb_send=20),
         voice(presets, "house-piano", "87.64.118", effect=NONE, chorus_send=0, reverb_send=10),
         organ,
         voice(presets, "house-piano", "87.65.121", keys=True, effect=EFFECT_2, chorus_send=0, reverb_send=30,
               pan=84)],
        keys,
        ["Intro", "Groove", "With organ chords", "Break"],
        [[groove] * 4, [EMPTY, bass, "same", EMPTY], [EMPTY, EMPTY, comping, "same"]])


def backing_bebop(presets):
    """Bebop, 220, after Max Roach with Charlie Parker: the first eight bars
    of rhythm changes in B♭, two chords a bar, the ride swung, the snare
    comping and "bombs" on the bass drum, a fast walking bass; an alto sax
    on the keys."""
    changes = ["Bb6", "G7", "Cm7", "F7", "Dm7", "G7", "Cm7", "F7",
               "Fm7", "Bb7", "Eb7", "Ab7", "Dm7", "G7", "Cm7", "F7"]
    kit_ = clip("Max", 2, drums(
        ride=(51, "x...x.g.x...x.g. x...x.g.x...x.g."), hat=(44, "....o.......o... ....o.......o..."),
        snare=(38, "......q.......g. ..g.......q....."),
        kick=(36, "q.........o..... q.....x.........")), swing8=SWING)
    walk = []
    for index, name in enumerate(changes):
        root, target = low(chord(name)[0]), low(chord(changes[(index + 1) % len(changes)])[0])
        walk += [(index * 8, [root], 4, 100), (index * 8 + 4, [target + 1 if root > target else target - 1], 4, 88)]
    stabs = [(index * 8 + 2, shell(name), 2, 58) for index, name in enumerate(changes)]
    return backing(
        "backing-bebop", "Bebop Rhythm Changes in B♭",
        jazz_parts(presets, "120.0.33", "87.68.29", "87.66.29", "87.64.7"),
        keyboard(presets, "house-piano", 220),
        ["Intro", "Groove", "With piano", "Break"],
        [[kit_] * 4, [EMPTY, clip(f"Rhythm changes: {names(changes)}", 8, walk), "same", EMPTY],
         [EMPTY, EMPTY, clip(f"Piano: {names(changes)}", 8, stabs, swing8=SWING), "same"]])


BACKING = [backing_modal_jazz, backing_two_five_one, backing_bossa, backing_neo_soul,
           backing_deep_house, backing_techno, backing_detroit_techno, backing_berlin_techno, backing_trance, backing_synthwave,
           backing_boom_bap, backing_trap, backing_funk, backing_disco_funk,
           backing_reggae, backing_reggaeton, backing_blues, backing_motown, backing_rock,
           backing_hard_bop, backing_coltrane_pedal, backing_poinciana, backing_brush_ballad,
           backing_jazz_boogaloo, backing_afro_cuban, backing_organ_soul_jazz, backing_bebop,
           backing_drum_and_bass, backing_liquid, backing_jungle, backing_piano_house, backing_90s_house, backing_downtempo]


SONGS = BACKING


# Fills and phrases ---------------------------------------------------------
# A drummer marks a phrase: a crash on its one, a fill into the next. Each
# backing track's loops of a bar or two become 4-bar phrases so, and a last
# scene, "Fill", plays a bar's fill once over the band, which goes on, then
# the drums go back to their groove (a one-shot; a scene leaves a track with
# no slot of its own playing).

CRASH = 49
KICK, PEDAL_HAT, RIDE_ = 36, 44, 51

# Each style: (turnaround from step, its lines; the Fill bar's lines; the
# crash's velocity; the keys the groove keeps under a turnaround).
FILL_STYLES = {
    "jazz": (8, dict(snare=(38, "........o.g.o.x."), bomb=(36, "..............o.")),
             dict(snare=(38, "o.g.o.g.x......."), tom=(48, "........o.o....."),
                  floor=(43, "............o.x."), bomb=(36, "..............o.")),
             80, {KICK, PEDAL_HAT, RIDE_}),
    "brush": (8, dict(snare=(38, "........g.g.o.o.")),
              dict(swirl=(40, "o...o..........."), snare=(38, "....g.g.o.o.o.x.")),
              50, {KICK, PEDAL_HAT, RIDE_, 40}),
    "rock": (12, dict(snare=(38, "............oo.."), tom=(47, "..............o."), floor=(43, "...............x")),
             dict(snare=(38, "xoox............"), hi=(48, "....ooox........"), mid=(45, "........ooxx...."),
                  floor=(43, "............xxxX"), kick=(36, "x...x...x...x...")),
             100, {KICK}),
    "shuffle": (8, dict(snare=(38, "........o.o.x.x.")),
                dict(snare=(38, "o.o.x.x........."), tom=(47, "........o.x....."), floor=(43, "............x.X."),
                     kick=(36, "x.......x.......")),
                100, {KICK}),
    "electronic": (12, dict(snare=(38, "............ggox")),
                   dict(snare=(38, "q.q.g.g.gggooxxX"), kick=(36, "x...x...........")),
                   80, {KICK}),
    "hiphop": (12, dict(snare=(38, "............g.o."), kick=(36, "..........x.....")),
               dict(kick=(36, "x.....x.x......."), snare=(38, "....x.......x.xx"), hat=(42, "x.x.x.x.x.x.....")),
               70, {KICK}),
    "trap": (12, dict(hat=(42, "............xxxx"), roll=(42, "............oooo", 3)),
             dict(hat=(42, "x.x.x.x.xxxxxxxx"), roll=(42, "........oooooooo", 3), kick=(36, "x.........x.....")),
             70, {KICK}),
    "reggae": (12, dict(tom=(47, "............o..."), floor=(43, "..............o.")),
               dict(rim=(37, "x...x..........."), tom=(47, "........o.o....."), floor=(43, "............o.x.")),
               70, {KICK}),
    "rolling": (12, dict(snare=(40, "............qgg.")),
                dict(snare=(40, "....o.......qggo"), ghost=(38, ".q.....q.q......"), low=(43, "..............g.")),
                70, {KICK, 42}),
    "soft": (12, dict(snare=(38, "............324.")),
             dict(snare=(38, "....5.......3245"), ghost=(38, ".2.....2.2......", 1), low=(43, "..............3.")),
             50, {KICK, 35, 42, 51, 82, 94}),
    "rim": (12, dict(rim=(40, "............324.")),
            dict(rim=(40, "....5.......3245"), ghost=(40, ".2.....2.2......", 1)),
            50, {KICK, 53}),
    "latin": (12, dict(hi=(50, "............o.o."), tom=(47, "...............x")),
              dict(hi=(50, "o.o.o.o........."), tom=(47, "........o.o....."), floor=(43, "............o.x.")),
              80, {KICK}),
}

# The tracks': their style, and the swing their drums have (sixteenths', eighths').
FILLS = {
    "backing-modal-jazz": ("jazz", 0, SWING), "backing-two-five-one": ("brush", 0, SWING),
    "backing-bossa-nova": ("latin", 0, 0), "backing-neo-soul": ("hiphop", 2, 0),
    "backing-deep-house": ("electronic", 2, 0), "backing-techno": ("electronic", 0, 0),
    "backing-trance": ("electronic", 0, 0), "backing-synthwave": ("electronic", 0, 0),
    "backing-boom-bap": ("hiphop", 2, 0), "backing-trap": ("trap", 0, 0),
    "backing-funk": ("rock", 0, 0), "backing-disco-funk": ("rock", 0, 0),
    "backing-reggae": ("reggae", 0, 0), "backing-reggaeton": ("hiphop", 0, 0),
    "backing-blues-shuffle": ("shuffle", 0, SWING), "backing-motown": ("rock", 0, 0),
    "backing-rock": ("rock", 0, 0), "backing-hard-bop": ("jazz", 0, SWING),
    "backing-coltrane-pedal": ("triplet", 0, 0), "backing-poinciana": ("latin", 0, 0),
    "backing-brush-ballad": ("brush", 0, SWING), "backing-jazz-boogaloo": ("rock", 0, 0),
    "backing-afro-cuban": ("latin", 0, 0), "backing-organ-soul-jazz": ("jazz", 0, SWING),
    "backing-bebop": ("jazz", 0, SWING), "backing-drum-and-bass": ("rolling", 0, 0),
    "backing-piano-house": ("electronic", 2, 0), "backing-downtempo": ("hiphop", 2, 0),
    "backing-detroit-techno": ("electronic", 0, 0), "backing-berlin-techno": ("electronic", 0, 0),
    "backing-jungle": ("rim", 0, 0), "backing-liquid-drum-and-bass": ("soft", 0, 0), "backing-90s-house": ("electronic", 2, 0),
}

PHRASE = 4  # bars


def held(each):
    """A clip's notes as (on, off, note, velocity), each on with its off."""
    notes, open_ = [], {}
    for tick, note, velocity in each["notes"]:
        if velocity:
            open_.setdefault(note, []).append((tick, velocity))
        elif open_.get(note):
            on, velocity_ = open_[note].pop(0)
            notes.append((on, tick, note, velocity_))
    return notes


def as_clip(name, bars, notes, once=False, stops=False):
    made = {"name": name, "bars": bars, "notes": tidy([(on, off, note, velocity) for on, off, note, velocity in notes])}
    if once:
        made["once"] = True
    if stops:
        made["stops"] = True
    return made


def fill_lines(style, which):
    """A style's turnaround (`which` 1) or Fill bar (2) as a clip's notes."""
    if style == "triplet":  # Elvin's: triplets round the toms
        lines = [dict(snare=(38, ".........goo")),
                 dict(snare=(38, "o.go.g......"), tom=(47, "......o.oo.."), floor=(43, "..........ox"),
                      bomb=(36, "...........o"))][which - 1]
        return triplets(**lines)
    return drums(**FILL_STYLES[style][which])


def phrased(each, style, swing, swing8):
    """A drum clip of a bar or two as a 4-bar phrase: a crash on its one,
    the last bar's end a turnaround (the groove's kick, ride and hi-hat
    pedal kept under it)."""
    if not each.get("notes") or each["bars"] not in (1, 2):
        return each
    if style == "triplet":  # from the last beat's first triplet
        cut, crash, keep = 9 * TRIPLET // STEP, 80, {KICK, RIDE_, PEDAL_HAT}
    else:
        cut, _, _, crash, keep = FILL_STYLES[style]
    length = each["bars"] * BAR
    notes = [(on + k * length, off + k * length, note, velocity)
             for k in range(PHRASE * BAR // length) for on, off, note, velocity in held(each)]
    last = (PHRASE - 1) * BAR
    notes = [n for n in notes if n[0] < last + cut * STEP or n[2] in keep]
    turn = held(clip("turn", 1, fill_lines(style, 1), swing=swing, swing8=swing8))
    notes += [(on + last, off + last, note, velocity) for on, off, note, velocity in turn if on >= cut * STEP]
    notes.append((0, STEP - 1, CRASH, crash))
    return as_clip(each["name"], PHRASE, notes)


def with_fills(preset, style, swing, swing8):
    """Its drums' loops as phrases, and a last scene, Fill, of one bar of
    fill played once (where there's room: eight scenes at most)."""
    song = preset["setup"]["song"]
    drums_ = song["tracks"][0]
    drums_["clips"] = [phrased(each, style, swing, swing8) for each in drums_["clips"]]
    if len(song["scenes"]) >= 8:
        return
    fill = held(clip("Fill", 1, fill_lines(style, 2), swing=swing, swing8=swing8))
    while len(drums_["clips"]) < len(song["scenes"]):
        drums_["clips"].append(copy.deepcopy(EMPTY))
    drums_["clips"].append(as_clip("Fill", 1, fill, once=True))
    song["scenes"].append("Fill")


def home(track, groove):
    """The notes a track strikes first in its groove (scene `groove`, or
    the first clip it has notes in): its home chord, or its home note."""
    clips = track["clips"]
    order = [groove] + [n for n in range(len(clips)) if n != groove]
    for n in order:
        if n < len(clips) and (ons := [e for e in clips[n]["notes"] if e[2]]):
            first = min(e[0] for e in ons)
            return sorted({e[1] for e in ons if e[0] == first})
    return []


# A style's ending rung on another cymbal than the crash: Jungle's on the
# ride's bell, its drums only the kick, the rim and the bell (30 Dec).
ENDING_CRASH = {"rim": 53}


def with_ending(preset, style, groove=1):
    """A last scene, Ending: each track a bar played once, then stopped
    (`stops`): the drums' kick and crash on the one, the bass its home
    note, every other part its home chord, each let ring the bar. Where
    there's room: eight scenes at most."""
    song = preset["setup"]["song"]
    if len(song["scenes"]) >= 8:
        return
    at = len(song["scenes"])
    crash = FILL_STYLES[style][3] if style in FILL_STYLES else 80
    ring = BAR - 4
    for index, track in enumerate(song["tracks"]):
        if index == 0:
            notes = [(0, ring, KICK, min(127, crash + 20)), (0, ring, ENDING_CRASH.get(style, CRASH), crash)]
        else:
            struck = home(track, groove)
            notes = [(0, ring, n, 96 if index == 1 else 80) for n in (struck[:1] if index == 1 else struck)]
        while len(track["clips"]) < at:
            track["clips"].append(copy.deepcopy(EMPTY))
        track["clips"].append(as_clip("Ending", 1, notes, once=True, stops=True) if notes else copy.deepcopy(EMPTY))
    song["scenes"].append("Ending")


# Tone and touch -------------------------------------------------------------

# Parts' tone, by index: synth basses one note at a time (Mono 0, Legato 1;
# Glide 1 Always, time 0–127, for an 808's or a 303's slide), pads and
# strings swelling in and out (attack, release up), stabs shorter (release
# down), basses darker (cutoff down); offsets from the sound's own.
MONO = dict(mono=0, legato=1)
SLIDE = dict(mono=0, legato=1, glide=1, glide_mode=0, glide_type=1, glide_time=24)
SWELL = dict(attack=18, release=24)
CHOP = dict(release=-14)
TONE = {
    "backing-deep-house": {1: dict(MONO, cutoff=-12)},
    "backing-techno": {1: SLIDE, 2: SWELL},
    "backing-trance": {1: MONO},
    "backing-synthwave": {1: MONO, 2: SWELL},
    "backing-trap": {1: dict(SLIDE, glide_time=40), 2: SWELL},
    "backing-reggaeton": {1: MONO},
    "backing-disco-funk": {3: dict(attack=10, release=16)},
    "backing-funk": {2: CHOP},
    "backing-motown": {2: CHOP},
    "backing-reggae": {2: CHOP},
    "backing-boom-bap": {2: dict(release=10)},
    "backing-neo-soul": {2: dict(release=10)},
    "backing-drum-and-bass": {1: dict(MONO, cutoff=10, resonance=10), 2: MONO, 3: SWELL},
    "backing-jungle": {2: SWELL},
    "backing-liquid-drum-and-bass": {1: MONO, 2: dict(release=20), 4: SWELL},
    "backing-detroit-techno": {1: MONO, 2: CHOP, 3: SWELL},
    "backing-berlin-techno": {1: MONO},
    "backing-90s-house": {1: CHOP},
    "backing-piano-house": {2: CHOP},
    "backing-downtempo": {3: SWELL, 4: dict(glide_time=40)},
}


# Kits key by key: a key's byte changed, kept with what the kit had (for
# Reset), read from the keyboard (`tools/probes/drums.py dump`, 14 Dec 2026).
DUMPS = ROOT / "tools/probes/drum-dumps-20261214-174217.json"
LEVEL_, PITCH_, PAN_, REVERB_, DECAY_ = 0x0E, 0x0F, 0x12, 0x18, 128 + 0x3B  # in a key's block
KEY_CUTOFF_ = 128 + 0x23  # its filter's cutoff (the type at 128 + 0x22)
KITS = {  # key: {byte: value}
    "backing-bebop": {38: {PITCH_: 62}, 36: {PITCH_: 63}},  # a small, tight kit
    "backing-hard-bop": {38: {PITCH_: 61}},
    "backing-boom-bap": {36: {PITCH_: 58}, 38: {PITCH_: 58, DECAY_: 50}},  # deep, fat
    "backing-neo-soul": {36: {PITCH_: 59}, 38: {PITCH_: 59}},
    "backing-funk": {46: {DECAY_: 25}, 38: {PITCH_: 58}},  # a tight open hat, a cracking snare
    "backing-disco-funk": {46: {DECAY_: 36}},
    "backing-reggae": {36: {PITCH_: 58}, 37: {PITCH_: 62}},
    "backing-synthwave": {38: {REVERB_: 127, DECAY_: 30}},  # the 80s' big snare
    "backing-jungle": {40: {KEY_CUTOFF_: 100}},  # the rim darker, the user's own setting (30 Dec)
}


def kit_edited(preset, keys):
    """Its kit's keys changed, each byte with what the kit had."""
    part = preset["setup"]["parts"][0]
    had = json.loads(DUMPS.read_text())[part["sound"].replace(".", "/")]["keys"]
    edits = {(e["block"]["key"], e["index"]): e for e in part.get("kit", [])}
    for key, changes in keys.items():
        for index, value in changes.items():
            edits[(key, index)] = {"block": {"key": key}, "index": index, "value": value,
                                   "was": had[str(key)][index]}
    part["kit"] = [edits[k] for k in sorted(edits)]


def toned(preset, parts):
    for index, settings in parts.items():
        values = preset["setup"]["parts"][index]["values"]
        for name, value in settings.items():
            [found] = [v for v in values if v["setting"] == name.replace("_", "-")]
            found["value"] = value


def touched(preset, tracks=(0, 1), spread=6):
    """Its drums' and bass's notes each struck a little harder or softer,
    as a player's: velocities only (a tick is too coarse to move one in
    time), seeded by the preset, so every run writes the same."""
    for track in tracks:
        if track >= len(preset["setup"]["song"]["tracks"]):
            continue
        for index, each in enumerate(preset["setup"]["song"]["tracks"][track]["clips"]):
            rng = random.Random(zlib.crc32(f"{preset['id']}/{track}/{index}".encode()))
            for event in each["notes"]:
                if event[2]:
                    event[2] = max(1, min(127, event[2] + rng.randint(-spread, spread)))


# Sound presets -------------------------------------------------------------
#
# Made from the app's own: splits to play with both hands (zones, each with
# its settings, the effects borrowed from where they were made), and layers.

C3, C5 = 48, 72


def zone(presets, preset, low, high, **settings):
    """A part on the keys from `low` to `high`, copied from a preset."""
    each = part(presets, preset, keys=True, **settings)
    each["low"], each["high"] = low, high
    return each


def split_moon_safari(presets):
    """Three zones, Moon Safari's instruments: Moog Bass below C3, mono,
    gliding a little; Femme Rhodes through its phaser with Solina strings
    swelling under it, C3 to B4; Femme MS-20 Lead, flanged, from C5 up,
    for a line over the chords with the right hand's reach."""
    keys = keyboard(presets, "femme-split", 84)
    setting(keys, "effect-chain", 7)  # side by side (Femme Split's in a row)
    borrow(keys, presets, "femme-rhodes", "effect-2", "effect-1")
    borrow(keys, presets, "femme-ms-20-lead", "effect-1", "effect-2")
    return {"id": "moon-safari-split", "name": "French Downtempo Split", "setup": {"keyboard": keys, "parts": [
        zone(presets, "moog-bass", 0, C3 - 1, effect=NONE, glide=1, glide_time=12),
        zone(presets, "femme-rhodes", C3, C5 - 1, effect=EFFECT_1),
        zone(presets, "solina-strings", C3, C5 - 1, effect=NONE, level=42, attack=45, release=30,
             chorus_send=80, reverb_send=70),
        zone(presets, "femme-ms-20-lead", C5, 127, effect=EFFECT_2, octave=-1, reverb_send=60)]}}


def stab_good_life(presets):
    """Good Life Stab A and Good Life Own as one ("be creative"): the
    detuned piano plus bass with the person's Housechord body. From one
    key, a minor chord: Honky-tonk on the root, third and fifth (A's),
    through the person's tempo delay (the pluck over it taken out, "remove
    part 4"); Housechord on the root, quiet and wide in the Juno chorus, for
    the house stab's body (Own's); SH-101 Bs 1 an octave down (both had
    it). Own's delay and its tone shaper (Effect 3, a spectrum) kept."""
    keys = keyboard(presets, "good-life-own", 121)
    honky = [part(presets, "good-life-stab-a", index, keys=True, level=80) for index in range(3)]
    return {"id": "good-life-stab", "name": "Detuned Piano Stab", "setup": {"keyboard": keys, "parts": [
        *honky,
        part(presets, "good-life-own", 0, keys=True, level=50, pan=48),
        part(presets, "good-life-stab-a", 3, keys=True)]}}


# Each effect type's settings as the app sets a new one, by the app's slot
# (`EffectType::settings` in `shared/src/mfx.rs`: a rate or time that can be
# a note is one slot, its note past the last Hz or ms, `RATE`, `TIME`): what
# `fx` starts from, and the only slots `effect` takes.
DEFAULTS = {
    1: {0: 1, 1: 15, 2: 7, 3: 15, 4: 0, 5: 10, 6: 15, 7: 0, 8: 1, 9: 15, 10: 127},
    2: {0: 9, 1: 15, 2: 24, 3: 24, 4: 15, 5: 15, 6: 12, 7: 9, 8: 1, 9: 127},
    3: {0: 60, 1: 60, 2: 60, 3: 0, 4: 127, 5: 0, 6: 127, 7: 0, 8: 64, 9: 127},
    4: {0: 4, 1: 6, 2: 0, 3: 15, 4: 15, 5: 127},
    5: {0: 0, 1: 1, 2: 60, 3: 40, 4: 0, 5: 1, 6: 0, 8: 216, 10: 80, 11: 50, 12: 127},
    6: {0: 127, 1: 32, 2: 96, 3: 0, 4: 127, 5: 32, 6: 96, 7: 0, 8: 64, 9: 127, 10: 32, 11: 96, 12: 0, 13: 127, 14: 64, 15: 32, 17: 219, 19: 50, 20: 0, 21: 1, 22: 40, 23: 0, 24: 127},
    7: {0: 64, 1: 64, 2: 15, 3: 15, 4: 127},
    8: {0: 1, 1: 60, 2: 50, 3: 0, 4: 0, 6: 40, 8: 60, 9: 0, 10: 15, 11: 15, 12: 127},
    9: {0: 0, 1: 64, 2: 0, 3: 3, 5: 20, 7: 127, 8: 0, 9: 60, 10: 50, 11: 15, 12: 15, 13: 64, 14: 127},
    10: {0: 8, 1: 1, 2: 127, 3: 0, 4: 127},
    11: {0: 2, 1: 64, 3: 10, 5: 40, 6: 1, 7: 40, 8: 49, 9: 127, 10: 15, 11: 15, 12: 127},
    14: {0: 3, 1: 120, 2: 80, 3: 127, 4: 64, 5: 15, 6: 15, 7: 127},
    17: {0: 0, 2: 80, 4: 96, 5: 15, 6: 15, 7: 127},
    18: {0: 0, 2: 80, 4: 96, 5: 15, 6: 15, 7: 127},
    19: {0: 0, 1: 127, 2: 32, 3: 96, 4: 0, 5: 127, 6: 32, 7: 96, 8: 0, 9: 127, 10: 32, 11: 96, 12: 0, 13: 127, 14: 64, 15: 64, 17: 219, 19: 50, 20: 0, 21: 60, 22: 127},
    20: {0: 127, 1: 0, 2: 30, 3: 127, 4: 127, 5: 0, 6: 30, 7: 0, 8: 127, 9: 0, 10: 30, 11: 127, 12: 0, 13: 0, 14: 30, 15: 0, 17: 219, 19: 50, 20: 0, 21: 60, 22: 0, 23: 0, 24: 127},
    21: {0: 0, 1: 8, 2: 120, 3: 3, 4: 127, 5: 10, 6: 140, 7: 11, 8: 127, 9: 96, 10: 127},
    22: {0: 0, 1: 0, 2: 8, 3: 140, 4: 97, 5: 77, 6: 107, 7: 18, 8: 170, 9: 107, 10: 87, 11: 127, 12: 10, 13: 15, 14: 15, 15: 107, 16: 0},
    23: {0: 2, 1: 6, 2: 20, 4: 10, 6: 30, 7: 90, 8: 15, 9: 15, 10: 50, 11: 127},
    24: {0: 2, 1: 6, 2: 20, 4: 10, 6: 40, 7: 90, 8: 79, 9: 15, 10: 15, 11: 50, 12: 127},
    26: {0: 20, 2: 10, 4: 30, 5: 0, 6: 20, 7: 20, 8: 50, 9: 127},
    28: {0: 10, 2: 10, 4: 40, 5: 90, 6: 15, 7: 15, 8: 50, 9: 127},
    29: {0: 0, 1: 7, 2: 20, 4: 10, 6: 40, 7: 90, 8: 0, 9: 15, 10: 15, 11: 50, 12: 127},
    35: {0: 80, 1: 1, 2: 15, 3: 15, 4: 64, 5: 64},
    36: {0: 80, 1: 1, 2: 15, 3: 15, 4: 64, 5: 48},
    37: {0: 64, 1: 64, 2: 1, 3: 1, 4: 15, 5: 15, 6: 64, 7: 100},
    38: {0: 127, 1: 61, 2: 1, 3: 3, 4: 15, 5: 15, 6: 64, 7: 80},
    39: {0: 1, 1: 11, 2: 90, 3: 100, 4: 1, 5: 64, 6: 64, 7: 75, 8: 0, 9: 0, 10: 1, 11: 14, 12: 1, 13: 127, 14: 0, 15: 64, 16: 80},
    40: {0: 20, 1: 64, 2: 6, 3: 15, 4: 15, 5: 127},
    41: {0: 32, 1: 64, 2: 2, 3: 6, 4: 15, 5: 15, 6: 127},
    43: {1: 600, 4: 600, 6: 0, 7: 0, 8: 0, 9: 59, 10: 17, 11: 15, 12: 15, 13: 50, 14: 127},
    44: {1: 1200, 3: 0, 4: 69, 5: 12, 6: 64, 7: 15, 8: 15, 9: 40, 10: 127},
    46: {1: 1313, 4: 1313, 6: 0, 7: 59, 8: 17, 10: 10, 12: 20, 13: 90, 14: 15, 15: 15, 16: 50, 17: 127},
    47: {1: 2610, 4: 2613, 7: 2616, 9: 59, 10: 17, 11: 127, 12: 127, 13: 127, 14: 15, 15: 15, 16: 50, 17: 127},
    50: {0: 30, 2: 1316, 4: 49, 5: 17, 6: 64, 7: 127, 9: 1313, 12: 1316, 15: 1316, 17: 54, 18: 17, 19: 0, 20: 127, 21: 127, 22: 64, 23: 15, 24: 15, 25: 40, 26: 127},
    51: {1: 375, 3: 60, 4: 10, 5: 59, 6: 17, 7: 0, 8: 127, 9: 127, 10: 127, 11: 15, 12: 15, 13: 40, 14: 127},
    52: {1: 2610, 4: 2613, 7: 2616, 9: 59, 10: 17, 11: 64, 12: 64, 13: 40, 14: 0, 15: 15, 16: 15, 17: 50, 18: 127},
    53: {1: 400, 3: 10, 4: 69, 5: 10, 6: 15, 7: 15, 8: 40, 9: 127},
    54: {1: 1200, 3: 10, 4: 69, 5: 10, 6: 64, 7: 15, 8: 15, 9: 40, 10: 127},
    55: {0: 3, 1: 64, 2: 60, 3: 15, 4: 15, 5: 64, 6: 64, 7: 64, 8: 1, 9: 64, 10: 20, 11: 100, 12: 127, 13: 127},
    56: {0: 1, 1: 0, 2: 13, 3: 1, 4: 10, 5: 20, 6: 0, 7: 17, 8: 64, 9: 0, 10: 17, 11: 0, 12: 15, 13: 15, 14: 100, 15: 127},
    57: {0: 5, 1: 5, 2: 1, 3: 13, 4: 15, 5: 15, 6: 100, 7: 80},
    61: {0: 31, 1: 50, 3: 0, 5: 49, 6: 15, 7: 15, 8: 50, 9: 127},
    62: {0: 36, 1: 50, 3: 0, 5: 49, 6: 0, 7: 127, 8: 12, 9: 50, 11: 0, 13: 49, 14: 127, 15: 127, 16: 15, 17: 15, 18: 50, 19: 127},
    64: {0: 4, 1: 0, 2: 110, 3: 17, 4: 15, 5: 15, 6: 30, 7: 127},
    75: {0: 20, 2: 10, 4: 40, 5: 50, 7: 500, 9: 69, 10: 12, 11: 30, 12: 127},
    78: {0: 110, 1: 0, 2: 26, 3: 0, 4: 10, 5: 21, 6: 0, 7: 24, 8: 12, 9: 1, 10: 0, 11: 14, 12: 6, 13: 14, 14: 0, 15: 2, 16: 17, 17: 127},
}
NOTES = ["1/64T", "1/64", "1/32T", "1/32", "1/16T", "1/32.", "1/16", "1/8T", "1/16.", "1/8", "1/4T",
         "1/8.", "1/4", "1/2T", "1/4.", "1/2", "1/1T", "1/2.", "1/1", "2/1T", "1/1.", "2/1"]


def RATE(note):  # noqa: N802
    """A rate that's a note value, as the app keeps it (past 200, the last Hz)."""
    return 201 + NOTES.index(note)


def TIME(note):  # noqa: N802
    """A time that's a note value, as the app keeps it (past 1300, the last ms)."""
    return 1301 + NOTES.index(note)


VK_ROTARY, AUTO_WAH, HUMANIZER, INFINITE_PHASER, AUTO_PAN, SLICER = 22, 8, 9, 14, 18, 20
TREMOLO, CHORUS, SHUFFLE_DELAY, TAPE_ECHO, LO_FI_NOISE, PITCH_SHIFTER, CHORUS_DELAY = 17, 23, 51, 55, 56, 61, 75


def fx(keys, unit, number, changes=None, reverb=0, chorus=0, pad=()):
    """An effect unit of type `number`, as the app sets a new one, with
    `changes` by slot; `pad`: what the red pad moves, as `effect`'s."""
    slots = DEFAULTS[number] | (changes or {})
    effect(keys, unit, number, slots, reverb=reverb, chorus=chorus, pad=pad)


def pad_on(keys, unit, pad):
    """The red pad given to a unit as it is: `(control, amount)`, as `effect`'s."""
    for control in range(4):
        target, amount = pad[control] if control < len(pad) else (0, 0)
        for name, value in (("effect-control-source", RED_PAD if target else 0),
                            ("effect-control-target", target), ("effect-control-amount", amount)):
            setting(keys, {name: {"control": control, "unit": unit}}, value)


def play(presets, sound, low=0, high=127, **settings):
    """A part on the keys playing a catalogue sound ("MSB.LSB.PC") from
    `low` to `high`, its offsets at 0, no effect unless one's given."""
    each = voice(presets, "house-piano", sound, keys=True, **{"effect": NONE, "chorus_send": 0,
                                                              "reverb_send": 30, **settings})
    each["low"], each["high"] = low, high
    return each


def made(id_, name, keys, parts):
    return {"id": id_, "name": name, "setup": {"keyboard": keys, "parts": parts}}


def base(presets, tempo, reverb=(ROOM_2, 60, 40), juno=False):
    """A keyboard with no effects, a reverb, the tempo; the Juno chorus on."""
    keys = keyboard(presets, "house-piano", tempo)
    room(keys, *reverb)
    if juno:
        setting(keys, "chorus-type", JUNO_CHORUS)
        setting(keys, "chorus-switch", 1)
    return keys


# The red pad's reach: the n-th of a type's controls (`EffectType::controls`).
# Each preset has an idea of its own: parts that play together, effects in a
# row (Effect 3 hears what comes out of Effect 1), a layer's wave changed.
OVERDRIVE, DISTORTION, LO_FI_COMPRESS, DELAY_ = 35, 36, 57, 43


def ms(note, tempo):
    """A note value's time in ms at `tempo`: 0.75 a dotted eighth."""
    return round(60000 / tempo * note)


def organ_trio(presets):
    """Jazz, gospel: an organ trio's left hand and right. Bs Pedal below C3
    (the pedals' bass); FullDraw Org above with Perc Organ 1 under it for
    the key click, both driven (Overdrive, Effect 1) into a rotary speaker
    (VK Rotary, Effect 3, after it) as a Hammond into a Leslie; the red pad
    held, the rotor fast."""
    keys = base(presets, 120, (ROOM_1, 50, 35))
    fx(keys, "effect-1", OVERDRIVE, {0: 45, 5: 90})
    fx(keys, "keyboard-effect", VK_ROTARY, pad=[(1, 63)])
    return made("organ-trio", "Organ Trio", keys, [
        play(presets, "87.66.90", 0, C3 - 1, reverb_send=10),
        play(presets, "87.73.18", C3, 127, effect=EFFECT_1, reverb_send=25),
        play(presets, "87.64.116", C3, 127, effect=EFFECT_1, level=45, release=-30, reverb_send=20)])


def clav_and_slap(presets):
    """Funk: Slap Bass below C3; Clavi 1 above through a touch wah (Auto
    Wah following how hard each note is struck, no sweep of its own),
    loud and bright, then a little drive (Effect 3), as Superstition's
    clavinet through an envelope filter."""
    keys = base(presets, 105, (ROOM_1, 40, 30))
    fx(keys, "effect-1", AUTO_WAH, {1: 45, 2: 60, 3: 100, 8: 0})
    fx(keys, "keyboard-effect", OVERDRIVE, {0: 35, 5: 90})  # a little drive after it, Superstition's
    return made("clav-and-slap", "Clav and Slap", keys, [
        play(presets, "87.66.53", 0, C3 - 1, reverb_send=10),
        play(presets, "87.65.33", C3, 127, effect=EFFECT_1, level=120, reverb_send=15)])


def lo_fi_keys(presets):
    """Lo-fi hip-hop, a worn tape: Wurly Trem 1, a copy an octave up a
    little flat and quiet, and Soft Pad wavering (slow vibrato), all
    crushed (Lo-fi Compress) into a tape echo that wows and flutters
    (Effect 3, after it)."""
    keys = base(presets, 82, (ROOM_1, 50, 35))
    fx(keys, "effect-1", LO_FI_COMPRESS, {0: 3, 1: 7, 3: 9, 6: 100})
    fx(keys, "keyboard-effect", TAPE_ECHO, {1: 80, 2: 35, 9: 30, 10: 75, 11: 45})
    return made("lo-fi-keys", "Lo-fi Keys", keys, [
        play(presets, "87.64.50", effect=EFFECT_1, vibrato_rate=-30, vibrato_depth=8, reverb_send=25),
        play(presets, "87.64.50", effect=EFFECT_1, octave=1, fine_tune=-12, level=35, reverb_send=25),
        play(presets, "87.71.82", effect=EFFECT_1, level=40, attack=20, release=20, vibrato_rate=-40,
             vibrato_depth=20, reverb_send=40)])


def gated_saw_pad(presets):
    """Trance: Organic Pad with Super Saw an octave up, cut into a trance
    gate (the Slicer, a pattern of our own, in time) and then echoed (a
    delay, a dotted eighth, Effect 3), so the gaps fill with repeats."""
    keys = base(presets, 128, (HALL_1, 80, 45))
    gate = [127, 0, 127, 0, 127, 127, 0, 127, 127, 0, 127, 0, 127, 127, 0, 127]
    fx(keys, "effect-1", SLICER, dict(enumerate(gate)))
    time = ms(0.75, 128)
    fx(keys, "keyboard-effect", DELAY_, {1: time, 4: time, 9: 40, 13: 25})
    return made("gated-saw-pad", "Gated Saw Pad", keys, [
        play(presets, "87.71.107", effect=EFFECT_1, reverb_send=40),
        play(presets, "87.68.12", effect=EFFECT_1, octave=1, level=50, reverb_send=40)])


def talking_lead(presets):
    """Funk, French house: Zapp's talk box. Syn Brass 1 and its octave
    below, mono and gliding, bends of a fifth, through the Humanizer
    (driven), its vowel moving once from each note struck, as a mouth
    shaping each word; then an eighth's echo (Effect 3)."""
    keys = base(presets, 104, (ROOM_2, 60, 35))
    fx(keys, "effect-1", HUMANIZER, {0: 1, 1: 60, 5: RATE("1/4"), 7: 127, 8: 1})
    time = ms(0.5, 104)
    fx(keys, "keyboard-effect", DELAY_, {1: time, 4: time, 9: 30, 13: 18})
    lead = dict(mono=0, legato=1, glide=1, glide_time=15, bend_range=7)
    return made("talking-lead", "Talking Lead", keys, [
        play(presets, "87.68.8", effect=EFFECT_1, reverb_send=20, **lead),
        play(presets, "87.68.8", effect=EFFECT_1, octave=-1, level=60, reverb_send=10, **lead)])


def dub_split(presets):
    """Reggae, dub: below C3 the sound system's bass, MG+SubOsc Bs (heard,
    where Sub Sonic alone was "hardly audible") with Sub Sonic under it; the GM2
    Harmonica above (a melodica's reed) through a tape echo always heard;
    the red pad held runs its repeats away, a dub mix's throw."""
    keys = base(presets, 75, (ROOM_2, 70, 40))
    fx(keys, "effect-1", TAPE_ECHO, {1: 70, 2: 60, 11: 60}, pad=[(2, 50)])
    return made("dub-split", "Dub Split", keys, [
        play(presets, "87.66.108", 0, C3 - 1, level=127, cutoff=-10, mono=0, reverb_send=0),
        play(presets, "87.67.1", 0, C3 - 1, level=90, mono=0, reverb_send=0),
        play(presets, "121.0.23", C3, 127, effect=EFFECT_1, reverb_send=30)])


def bossa_split(presets):
    """Bossa nova: three zones, Ac Bass 2 below C3, Nylon Gtr C3 to B4
    with a little chorus, a flute from C5 for the tune."""
    keys = base(presets, 130, (ROOM_2, 64, 40))
    fx(keys, "effect-1", CHORUS, {10: 30})
    return made("bossa-split", "Bossa Split", keys, [
        play(presets, "87.66.27", 0, C3 - 1, reverb_send=15),
        play(presets, "87.65.112", C3, C5 - 1, effect=EFFECT_1, reverb_send=35),
        play(presets, "121.0.74", C5, 127, octave=-1, reverb_send=55)])


def beat_and_bass(presets):
    """Hip-hop, finger drumming: the Lo-fi Kit (its keys as edited) below
    C4, a kick on C2; Big Mini 2 from C4, two octaves down, mono."""
    keys = keyboard(presets, "lo-fi-kit", 90)
    drums_ = part(presets, "lo-fi-kit", keys=True)
    drums_["low"], drums_["high"] = 0, 59
    return made("beat-and-bass", "Beat and Bass", keys, [
        drums_, play(presets, "87.66.68", 60, 127, octave=-2, mono=0, reverb_send=0, release=-20)])


# What each sound holds, read from the GO:KEYS (`tools/probes/sounds.py
# dump`): the `was` of a layer edit.
SOUND_DUMPS = Path(__file__).resolve().parents[1] / "probes/sound-dumps.json"
LFO_NOTES = ["1/64T", "1/64", "1/32T", "1/32", "1/16T", "1/32D", "1/16", "1/8T", "1/16D", "1/8", "1/4T",
             "1/8D", "1/4", "1/2T", "1/4D", "1/2", "1/1T", "1/2D", "1/1", "2/1T", "1/1D", "2/1"]
# A tone's settings by Roland's offset (`LayerControl` in `shared/src/layer.rs`).
FINE, CUTOFF_, RESONANCE_ = 0x02, 0x49, 0x4D
LFO2_WAVE, LFO2_RATE, LFO2_TRIGGER, LFO2_FILTER, STEP_TYPE, STEP_FIRST = 0x7B, 0x7C, 128 + 4, 128 + 6, 128 + 9, 128 + 10
STEP_WAVE, SLOPES = 12, 1
PITCH_DEPTH, PITCH_ATTACK, PITCH_DECAY = 0x3A, 0x3F, 0x40
LFO1_RATE, LFO1_TRIGGER, LFO1_PITCH, LFO1_FILTER, LFO1_AMP = 0x6E, 0x76, 0x77, 0x78, 0x79
TRIANGLE = 1
# The tone mix table, by layer (0-3): the velocity a layer plays from and to.
VELOCITY_LOW, VELOCITY_HIGH = 10, 11
LFO2_PITCH, LFO2_AMP = 128 + 5, 128 + 7
COARSE, PAN_, WAVE_LEFT, WAVE_RIGHT, FILTER_TYPE = 0x01, 0x04, 0x2C, 0x30, 0x48
LAYER_SWITCH = 5  # the tone mix table: a layer's row at 9 × layer
SIGNED = {COARSE, FINE, PITCH_DEPTH, LFO1_PITCH, LFO1_FILTER, LFO1_AMP, LFO2_PITCH, LFO2_FILTER, LFO2_AMP}


def lfo_note(note):
    """A layer LFO's rate that's a note value: past 127."""
    return 128 + LFO_NOTES.index(note)


def edit_layers(part, sound, changes):
    """Layer edits on a part playing `sound` ("MSB.LSB.PC"), as the Layers tab
    writes them: `changes` {tone (1-4): {offset: value}} or {"mix": {offset:
    value}} (the tone mix table: a layer's row at 9 × layer), a rate as two
    nibbles, a signed setting given from 0 (stored +64); each byte's `was`
    what the sound holds (read from the GO:KEYS)."""
    held = json.loads(SOUND_DUMPS.read_text())[sound]
    edits = []
    for tone, settings in changes.items():
        for offset, value in sorted(settings.items()):
            if tone == "mix":
                pairs = [(offset, value)]
            elif offset in (WAVE_LEFT, WAVE_RIGHT):
                pairs = list(zip(range(offset, offset + 4), nibbles(value)))
            elif offset in (LFO2_RATE, LFO1_RATE):
                pairs = [(offset, value >> 4), (offset + 1, value & 0xF)]
            elif offset in SIGNED or offset >= STEP_FIRST:
                pairs = [(offset, value + 64)]
            else:
                pairs = [(offset, value)]
            for at, byte in pairs:
                block = "mix" if tone == "mix" else f"tone-{tone}"
                was = held[block][at]
                if byte != was:
                    edits.append({"block": block, "index": at, "value": byte, "was": was})
    order = ["mix", "tone-1", "tone-2", "tone-3", "tone-4", "common"]
    part["layers"] = sorted(part.get("layers", []) + edits, key=lambda edit: (order.index(edit["block"]), edit["index"]))
    return part  # in the app's order, by block then byte, as a recalled preset reads back


def nibbles(value):
    return [(value >> shift) & 0xF for shift in (12, 8, 4, 0)]


def ballad_ep(presets):
    """80s pop: FM EP 1 with its fourth layer's wave changed for D-50 Bell
    A, the decade's bell piano (as the Layers tab writes it), through
    Chorus → Delay; a quiet Strings Pad swelling under it; a hall."""
    keys = base(presets, 76, (HALL_1, 80, 50))
    fx(keys, "effect-1", CHORUS_DELAY, {5: 60, 11: 25})
    ep = play(presets, "87.64.48", effect=EFFECT_1, reverb_send=40)
    ep["layers"] = [{"block": "tone-4", "index": 0x2C + n, "value": new, "was": was}
                    for n, (was, new) in enumerate(zip(nibbles(152), nibbles(553))) if was != new]
    return made("80s-ballad-ep", "80s Ballad EP", keys, [
        ep, play(presets, "87.71.93", level=35, attack=40, release=30, reverb_send=60)])


def choir_and_strings(presets):
    """Film: Choir Aahs 1 turning slowly (Infinite Phaser), Full Strings
    under it, both slow; the GM2 Celesta an octave up, quiet, for the
    sparkle on every chord; a long hall."""
    keys = base(presets, 70, (HALL_2, 100, 55))
    fx(keys, "effect-1", INFINITE_PHASER, {1: 30, 3: 70})
    return made("choir-and-strings", "Choir and Strings", keys, [
        play(presets, "87.70.118", effect=EFFECT_1, attack=25, release=30, reverb_send=70),
        play(presets, "87.67.51", level=60, attack=35, release=35, reverb_send=70),
        play(presets, "121.0.9", octave=1, level=40, reverb_send=80)])


def kalimba_drops(presets):
    """World, ambient: the GM2 Kalimba left, the Koto an octave up right,
    a Music Box two octaves up in the middle, quiet, all through a shuffle
    delay bouncing between the sides."""
    keys = base(presets, 100, (ROOM_2, 70, 45))
    fx(keys, "effect-1", SHUFFLE_DELAY, {13: 35, 5: 45})
    return made("kalimba-drops", "Kalimba Drops", keys, [
        play(presets, "121.0.109", effect=EFFECT_1, pan=44, reverb_send=40),
        play(presets, "121.0.108", effect=EFFECT_1, octave=1, level=55, pan=84, reverb_send=40),
        play(presets, "121.0.11", effect=EFFECT_1, octave=2, level=35, reverb_send=50)])


PHASER_, FLANGER_, COMPRESSOR_ = 11, 24, 40
MONO_GLIDE = dict(mono=0, legato=1, glide=1)


def flash_light_split(presets):
    """P-funk, after Parliament's "Flash Light": Bernie Worrell's stacked
    Minimoogs below C3, Big Mini 1 and Big Mini 2 an octave under it, mono,
    sliding; Solina strings above, through their phaser."""
    keys = base(presets, 108, (ROOM_2, 60, 40), juno=True)
    borrow(keys, presets, "solina-strings", "effect-1", "effect-1")
    return made("flash-light-split", "P-Funk Bass Split", keys, [
        play(presets, "87.66.67", 0, C3 - 1, level=110, reverb_send=5, glide_time=15, **MONO_GLIDE),
        play(presets, "87.66.68", 0, C3 - 1, octave=-1, level=85, reverb_send=0, glide_time=15, **MONO_GLIDE),
        zone(presets, "solina-strings", C3, 127, effect=EFFECT_1)])


def g_funk_split(presets):
    """G-funk, after Dr. Dre's "Nuthin' but a 'G' Thang": the whine above
    C4, Sine Lead 1 an octave up, mono, a short glide and vibrato coming
    in late; Big Mini 3 below, round; a little echo on the whine."""
    keys = base(presets, 92, (ROOM_2, 60, 35))
    time = ms(0.75, 92)
    fx(keys, "effect-1", DELAY_, {1: time, 4: time, 9: 25, 13: 15})
    return made("g-funk-split", "G-Funk Whine Split", keys, [
        play(presets, "87.67.14", 0, 59, level=110, reverb_send=5, mono=0, legato=1),
        play(presets, "87.68.118", 60, 127, effect=EFFECT_1, octave=1, glide_time=10, vibrato_depth=18,
             vibrato_delay=40, reverb_send=25, **MONO_GLIDE)])


def chameleon_bass(presets):
    """Jazz-funk, after Herbie Hancock's "Chameleon" (an ARP Odyssey):
    Alpha ResoBs's resonant quack, Big Mini 1 under it for weight, mono
    and sliding, through an overdrive."""
    keys = base(presets, 96, (ROOM_1, 40, 30))
    fx(keys, "effect-1", OVERDRIVE, {0: 40, 5: 85})
    return made("chameleon-bass", "Jazz-Funk Quack Bass", keys, [
        play(presets, "87.67.21", effect=EFFECT_1, resonance=20, glide_time=8, reverb_send=5, **MONO_GLIDE),
        play(presets, "87.66.67", effect=EFFECT_1, level=55, glide_time=8, reverb_send=0, **MONO_GLIDE)])


def ob_brass(presets):
    """80s, after Van Halen's "Jump" and Prince's "1999" (both an
    Oberheim): Ox Brass and JP8000 Brass a little apart, the second
    blooming later, both wobbling slowly (vibrato) through a chorus."""
    keys = base(presets, 130, (HALL_1, 70, 40))
    fx(keys, "effect-1", CHORUS, {6: 50, 10: 45})
    return made("ob-brass", "OB Brass", keys, [
        play(presets, "87.68.7", effect=EFFECT_1, vibrato_rate=-30, vibrato_depth=6, reverb_send=30),
        play(presets, "87.67.125", effect=EFFECT_1, fine_tune=8, attack=12, level=80, vibrato_rate=-25,
             vibrato_depth=6, reverb_send=30)])


def axel_f_split(presets):
    """Synthwave, after Harold Faltermeyer's "Axel F": JupiterLead1 above
    C3, mono and snappy, an eighth's echo; Big Mini 1 below for the bass."""
    keys = base(presets, 118, (ROOM_2, 60, 35))
    time = ms(0.5, 118)
    fx(keys, "effect-1", DELAY_, {1: time, 4: time, 9: 25, 13: 18})
    return made("axel-f-split", "80s Synth Split", keys, [
        play(presets, "87.66.67", 0, C3 - 1, level=110, reverb_send=5, mono=0, legato=1),
        play(presets, "87.68.49", C3, 127, effect=EFFECT_1, reverb_send=25, glide_time=5, **MONO_GLIDE)])


def nightcall_split(presets):
    """Synthwave, after Kavinsky's "Nightcall": Unison Bass below C3, dark
    and resonant, mono; above, three JP Saw Leads a little apart, short
    as plucks, wide in the Juno chorus."""
    keys = base(presets, 90, (HALL_1, 80, 45), juno=True)
    saws = [play(presets, "87.69.25", C3, 127, fine_tune=tune, decay=-25, release=-15, level=80,
                 pan=pan, chorus_send=110, reverb_send=40, mono=1)
            for tune, pan in ((-10, 40), (0, 64), (10, 88))]
    return made("nightcall-split", "Synthwave Pluck Split", keys, [
        play(presets, "87.66.125", 0, C3 - 1, cutoff=-30, resonance=25, level=110, reverb_send=5, mono=0),
        *saws])


def da_funk_lead(presets):
    """French house, after Daft Punk's "Da Funk": Saw Lead 2, mono, with
    its octave below, through a band-pass wah that opens with how hard it's
    played (Auto Wah), then driven (Overdrive, Effect 3)."""
    keys = base(presets, 112, (ROOM_1, 40, 30))
    fx(keys, "effect-1", AUTO_WAH, {0: 1, 1: 50, 2: 80, 3: 90, 8: 0})
    fx(keys, "keyboard-effect", OVERDRIVE, {0: 70, 5: 70})
    return made("da-funk-lead", "French House Lead", keys, [
        play(presets, "87.68.53", effect=EFFECT_1, reverb_send=15, glide_time=10, **MONO_GLIDE),
        play(presets, "87.68.53", effect=EFFECT_1, octave=-1, level=55, reverb_send=5, glide_time=10, **MONO_GLIDE)])


def dub_techno_chord(presets):
    """Dub techno, after Basic Channel: a minor chord from one key on JUNO
    Poly, short, through a band-pass swept slowly (Super Filter) into a
    tape echo repeating long (Effect 3); the red pad held, more repeats."""
    keys = base(presets, 120, (HALL_1, 90, 45))
    fx(keys, "effect-1", SUPER_FILTER, {0: 1, 2: 70, 3: 70, 10: 60})
    fx(keys, "keyboard-effect", TAPE_ECHO, {1: 60, 2: 80, 11: 80}, pad=[(2, 35)])
    return made("dub-techno-chord", "Dub Techno Chord", keys, [
        play(presets, "87.69.43", effect=EFFECT_1, coarse_tune=step, decay=-30, release=-25, level=85,
             reverb_send=40) for step in (0, 3, 7)])


def the_bells(presets):
    """Techno, after Jeff Mills's "The Bells": JUNO Bell ringing long, FM
    Syn Bell an octave up, short and a little sharp, driven lightly."""
    keys = base(presets, 135, (ROOM_2, 60, 35))
    fx(keys, "effect-1", OVERDRIVE, {0: 30, 5: 85})
    return made("the-bells", "Detroit Techno Bells", keys, [
        play(presets, "87.65.75", effect=EFFECT_1, release=10, reverb_send=30),
        play(presets, "87.65.61", effect=EFFECT_1, octave=1, decay=-30, release=-30, fine_tune=7, level=75,
             reverb_send=30)])


def oxygene_strings(presets):
    """Ambient, after Jean-Michel Jarre's "Oxygène": Stringz 101 and
    JUNO-106 Str a little apart below C5 through a slow, deep phaser into
    a tape echo (Effect 3), the Juno chorus wide; Sine Lead 2 from C5,
    gliding, for the tune."""
    keys = base(presets, 100, (HALL_2, 100, 50), juno=True)
    fx(keys, "effect-1", PHASER_, {0: 2, 3: 4, 5: 100, 7: 80})
    fx(keys, "keyboard-effect", TAPE_ECHO, {2: 55, 11: 55})
    return made("oxygene-strings", "Space Synth Strings", keys, [
        play(presets, "87.67.45", 0, C5 - 1, effect=EFFECT_1, chorus_send=100, reverb_send=50),
        play(presets, "87.71.123", 0, C5 - 1, effect=EFFECT_1, fine_tune=-8, level=80, chorus_send=100,
             reverb_send=50),
        play(presets, "87.68.119", C5, 127, effect=EFFECT_1, octave=-1, glide_time=30, vibrato_depth=10,
             reverb_send=60, **MONO_GLIDE)])


def ascent_pad(presets):
    """Ambient, after Brian Eno's "An Ending (Ascent)": Soft Pad swelling
    slowly, a copy two octaves down and dry, OB Aaahs an octave up, all
    reverb; a long hall."""
    keys = base(presets, 60, (HALL_2, 127, 70))
    swell = dict(attack=45, release=45)
    return made("ascent-pad", "Ascent Pad", keys, [
        play(presets, "87.71.82", level=80, reverb_send=60, **swell),
        play(presets, "87.71.82", octave=-2, level=70, reverb_send=0, **swell),
        play(presets, "87.71.104", octave=1, level=60, reverb_send=127, **swell)])


def theremin_lead(presets):
    """Trip-hop, after Portishead's "Mysterons" (an SH-101 made a
    theremin): Sine Lead 1, mono, a long glide and a slow vibrato, into a
    dark tape echo."""
    keys = base(presets, 80, (HALL_1, 90, 50))
    fx(keys, "effect-1", TAPE_ECHO, {1: 50, 2: 45, 4: 6, 11: 55})
    return made("theremin-lead", "Theremin Lead", keys, [
        play(presets, "87.68.118", effect=EFFECT_1, glide_time=60, vibrato_rate=-15, vibrato_depth=25,
             reverb_send=50, **MONO_GLIDE)])


def teardrop_split(presets):
    """Trip-hop, after Massive Attack's "Teardrop" (77 bpm, in A): two
    keyboard parts, as Neil Davidge told Sound On Sound. Below C3 the
    piano's low notes in octaves, an out-of-tune upright's colour: Piano 1,
    Honky-tonk a little flat, Piano 1 an octave down, through a slow
    rotary (Effect 1); no Moog carrying it. From C3 the harpsichord riff:
    Harpsichord and CoupleHarpsi a little sharp, panned apart, with Piano 1
    far back for body. All of it on worn vinyl (Lo-fi Noise: the disc's
    crackle, a little hiss, the top rolled off), the right hand through
    Effect 2, the left after the rotary (Effect 3). A short, dark room."""
    keys = base(presets, 77, (ROOM_1, 50, 40))
    fx(keys, "effect-1", VK_ROTARY)
    vinyl = {0: 1, 1: 1, 2: 10, 5: 15, 6: 0, 8: 60}
    fx(keys, "effect-2", LO_FI_NOISE, vinyl)
    fx(keys, "keyboard-effect", LO_FI_NOISE, vinyl)
    return made("teardrop-split", "Trip-Hop Harpsichord Split", keys, [
        play(presets, "121.0.1", 0, C3 - 1, effect=EFFECT_1, level=110, reverb_send=30),
        play(presets, "121.0.4", 0, C3 - 1, effect=EFFECT_1, level=85, fine_tune=-8, reverb_send=30),
        play(presets, "121.0.1", 0, C3 - 1, effect=EFFECT_1, octave=-1, level=60, reverb_send=20),
        play(presets, "121.0.7", C3, 127, effect=EFFECT_2, level=127, pan=40, reverb_send=35),
        play(presets, "87.73.10", C3, 127, effect=EFFECT_2, level=100, fine_tune=6, pan=88, reverb_send=35),
        play(presets, "121.0.1", C3, 127, effect=EFFECT_2, level=50, reverb_send=30)])


def dubstep_wobble(presets):
    """Dubstep, 140 bpm, the wobble made inside the sound, and played: how
    hard a note is struck picks its wobble, each synced to the tempo, so the
    keyboard's tempo slows or quickens them all. Played softest, a heaving
    wobble in quarters; softly, a rolling one in eighth triplets; harder,
    sixteenths; hardest, thirty-seconds that blur into a growl. Saw&MG
    Bass2's three saw layers each answer a range of velocity (the tone mix
    table), and a second Saw&MG Bass2 plays only the softest, on one saw.
    Each saw's LFO1, a triangle from each note struck, opens and shuts a
    low, resonant filter and pumps its level with it, and its pitch dips a
    little as it starts, the rubbery bend. No drive: it's more rubbery
    without. The MG Bass layer, at every velocity, and Sub Sonic stay clean
    under it."""
    keys = base(presets, 140, (ROOM_1, 30, 20))

    def wobble(note):
        return {0x6D: TRIANGLE, LFO1_RATE: lfo_note(note), LFO1_TRIGGER: 1, LFO1_FILTER: 63, LFO1_AMP: 20,
                CUTOFF_: 40, RESONANCE_: 50, PITCH_DEPTH: 2, PITCH_ATTACK: 0, PITCH_DECAY: 35}

    def ranges(*bands):
        return {row + 9 * layer: value for layer, (low, high) in enumerate(bands)
                for row, value in ((VELOCITY_LOW, low), (VELOCITY_HIGH, high))}
    SWITCH = 5
    bass = dict(mono=0, legato=1, reverb_send=0)
    played = edit_layers(play(presets, "87.66.107", level=120, **bass), "87.66.107", {
        "mix": {0x04: 1, **ranges((41, 80), (81, 108), (109, 127))},
        1: wobble("1/8T"), 2: wobble("1/16"), 3: wobble("1/32")})
    softest = edit_layers(play(presets, "87.66.107", level=120, **bass), "87.66.107", {
        "mix": {0x04: 1, **ranges((1, 40)), SWITCH + 9: 0, SWITCH + 18: 0, SWITCH + 27: 0},
        1: wobble("1/4")})
    return made("dubstep-wobble", "Dubstep Wobble", keys, [
        played, softest, play(presets, "87.67.1", level=115, **bass)])


def warped_tape_synth(presets):
    """Downtempo, after Boards of Canada: 80s Saws 1 and Pure Square a
    little apart, swelling slowly and dark, the pitch wavering as worn tape
    does, through Lo-fi Noise into a tape echo that wows (Effect 3)."""
    keys = base(presets, 90, (ROOM_2, 70, 45))
    fx(keys, "effect-1", LO_FI_NOISE, {5: 10, 8: 30, 14: 70})
    fx(keys, "keyboard-effect", TAPE_ECHO, {2: 35, 9: 25, 10: 90, 11: 35})
    tape = dict(attack=20, cutoff=-25, vibrato_rate=-40, vibrato_depth=10, mono=1, reverb_send=40)
    return made("warped-tape-synth", "Warped Tape Synth", keys, [
        play(presets, "87.69.51", effect=EFFECT_1, **tape),
        play(presets, "87.68.76", effect=EFFECT_1, fine_tune=6, level=70, **tape)])


def dub_techno_groove(presets):
    """Dub techno, one key, 120 bpm: Auto Trance2's kick on every beat, an
    octave over Roland's so the sub doesn't cover it, its hats moved to
    the offbeats. JUNO Poly, three of its saws a minor chord,
    stabbing on a syncopated rhythm through a band-pass swept slowly (Super
    Filter) into a tape echo repeating long; Sub Sonic held under it."""
    keys = base(presets, 120, (HALL_1, 90, 45))
    fx(keys, "effect-1", SUPER_FILTER, {0: 1, 2: 70, 3: 70, 4: 12, 10: 60})  # +12 dB: the band-pass is quiet
    fx(keys, "keyboard-effect", TAPE_ECHO, {1: 60, 2: 80, 11: 80}, pad=[(2, 35)])
    drums = roland_drums(presets, AUTO_TRANCE_2, (3, 4), {4: "..X...X...X...X."},
                         {3: {COARSE: -12}}, reverb_send=10)  # an octave over Roland's, above the sub
    chord = stock(presets, JUNO_POLY, "..X....x..x.....", "1/8", tones=(1, 2, 3),
                  layers={2: {COARSE: 3}, 3: {COARSE: 7}}, effect=EFFECT_1, reverb_send=40)
    sub = play(presets, SUB_SONIC, level=70, reverb_send=0)
    return made("dub-techno-groove", "Dub Techno Groove", keys, [drums, chord, sub])


GROOVE_BASE = "87.72.45"  # ElectroDisco: four layers built to step, each rewritten
LFO1_WAVE, SAW_DOWN = 0x6D, 3
NOISE, SINE_WAVE, MG_BASS, JP8_SAW, TIGHT_CLAV, PIANO_L, PIANO_R = 636, 625, 328, 591, 165, 49, 50
LPF, BPF, HPF = 1, 2, 3


LEVELS = {"X": 36, "x": 18, "o": 0, "g": -14, ".": -36}  # an accent, a hit, as set, a ghost note, silent


def step_levels(pattern):
    """A 16-step pattern on a layer's level, a step each LEVELS character."""
    return {STEP_FIRST + n: LEVELS[on] for n, on in enumerate(pattern)}


def step_line(notes, wide=False):
    """A 16-step line: each step a semitone from the key (-4 to +7, so its
    level stays near the layer's: the same LFO moves both; `wide`, its
    level not moved, -12 to +12), or None, silent. At pitch depth +51
    three units are a semitone (Roland's grooves)."""
    low, high = (-12, 12) if wide else (-4, 7)
    assert all(note is None or low <= note <= high for note in notes), notes
    return {STEP_FIRST + n: -36 if note is None else 3 * note for n, note in enumerate(notes)}


def hit(pattern, decay, wave=None, right=0, coarse=0, filter_type=LPF, cutoff=127, resonance=0, level=127,
        pan=64, pluck=0, rate="1/1", sweep=None, glide=False):
    """A layer of a groove: `wave` (unchanged if None) at `coarse`, playing
    `pattern` (LEVELS characters, or a `step_line` list; None, held) over
    `rate` from each note, each step dying away over `decay` (LFO1, saw
    down, on its level; `pluck`, the same on its filter). With `sweep`,
    a depth, it isn't chopped: LFO1, a triangle at `decay`, sweeps its
    filter, a wah. A line with `glide` slides from step to step."""
    line = isinstance(pattern, list)
    held = sweep is not None
    steps = step_line(pattern) if line else step_levels(pattern) if pattern else {}
    rests = pattern is not None and (not line or None in pattern)
    return {**({WAVE_LEFT: wave, WAVE_RIGHT: right} if wave else {}), COARSE: coarse, 0x00: level, PAN_: pan,
            FILTER_TYPE: filter_type, CUTOFF_: cutoff, RESONANCE_: resonance,
            LFO1_WAVE: TRIANGLE if held else SAW_DOWN, LFO1_RATE: lfo_note(decay), LFO1_TRIGGER: 1, LFO1_PITCH: 0,
            LFO1_FILTER: sweep if held else pluck, LFO1_AMP: 0 if held else 63,
            LFO2_WAVE: STEP_WAVE, LFO2_RATE: lfo_note(rate), LFO2_TRIGGER: 1, STEP_TYPE: SLOPES if glide else 0,
            LFO2_PITCH: 51 if line else 0, LFO2_FILTER: 0, LFO2_AMP: 63 if rests else 0, **steps}


def groove(presets, layers, **settings):
    """A part playing GROOVE_BASE with `layers` {1-4: `hit`}, the rest off."""
    off = {LAYER_SWITCH + 9 * (tone - 1): 0 for tone in range(1, 5) if tone not in layers}
    return edit_layers(play(presets, GROOVE_BASE, level=127, mono=0, **settings), GROOVE_BASE,
                       {"mix": off, **layers} if off else layers)


def kick(pattern, decay="1/8", drop=41):
    """The Sine an octave down, its pitch dropping `drop` each hit, as
    ElectroDisco's: longer `decay`, a boom."""
    return {**hit(pattern, decay, SINE_WAVE, coarse=-12), LFO1_PITCH: drop}


def snare(pattern, cutoff=80, decay="1/8", level=115):
    """Noise through a band-pass: a snare, or higher and shorter, a clap."""
    return hit(pattern, decay, NOISE, filter_type=BPF, cutoff=cutoff, resonance=10, level=level)


def hats(pattern, decay="1/32", cutoff=100, level=90, pan=72):
    """High-passed noise: short, closed hats or a shaker; long, open."""
    return hit(pattern, decay, NOISE, filter_type=HPF, cutoff=cutoff, level=level, pan=pan)


SOFT_OB_PAD = "87.71.72"
AMP_SUSTAIN = 0x6C  # the amp envelope's level 3, held while the key is


def rhythm(pattern, decay="1/16", rate="1/1", pluck=0, wide=False):
    """A layer of a stock sound made to play `pattern` (LEVELS characters,
    or a `step_line` list) over `rate` from each note, each step dying away
    over `decay`; its wave, filter and level as the sound has them, its
    sustain held up so a sound that fades still sounds at the bar's end.
    A `wide` line spans two octaves, its level left alone (no rests)."""
    line = isinstance(pattern, list)
    return {LFO1_WAVE: SAW_DOWN, LFO1_RATE: lfo_note(decay), LFO1_TRIGGER: 1, LFO1_PITCH: 0, LFO1_FILTER: pluck,
            LFO1_AMP: 63, LFO2_WAVE: STEP_WAVE, LFO2_RATE: lfo_note(rate), LFO2_TRIGGER: 1, STEP_TYPE: 0,
            LFO2_PITCH: 51 if line else 0, LFO2_FILTER: 0, LFO2_AMP: 0 if wide else 63, AMP_SUSTAIN: 127,
            **(step_line(pattern, wide) if line else step_levels(pattern))}


def stock(presets, sound, pattern, decay="1/16", tones=None, pluck=0, layers=None, wide=False, **settings):
    """A part playing `sound` (one read from the GO:KEYS) with its own
    layers, `tones` (all that are on, if None) playing `pattern`, or each
    its own ({tone: pattern}); `layers` {tone: {offset: value}} more; the
    others switched off."""
    mix = json.loads(SOUND_DUMPS.read_text())[sound]["mix"]
    on = [tone for tone in range(1, 5) if mix[LAYER_SWITCH + 9 * (tone - 1)]]
    each = pattern if isinstance(pattern, dict) else {tone: pattern for tone in tones or on}
    off = {LAYER_SWITCH + 9 * (tone - 1): 0 for tone in on if tone not in each}
    return edit_layers(play(presets, sound, **{"level": 127, "mono": 0, **settings}), sound, {
        **({"mix": off} if off else {}),
        **{tone: {**rhythm(line, decay, pluck=pluck, wide=wide), **(layers or {}).get(tone, {})}
           for tone, line in each.items()}})


def roland_drums(presets, sound, drums, patterns=None, layers=None, **settings):
    """The drum layers (`drums`) of one of Roland's grooves (Beats &
    Grooves) as Roland made them, but for `patterns` {tone: LEVELS
    pattern} played instead and `layers` {tone: {offset: value}} set; its
    other layers switched off."""
    mix = json.loads(SOUND_DUMPS.read_text())[sound]["mix"]
    off = {LAYER_SWITCH + 9 * (tone - 1): 0 for tone in range(1, 5)
           if mix[LAYER_SWITCH + 9 * (tone - 1)] and tone not in drums}
    return edit_layers(play(presets, sound, **{"level": 127, "mono": 0, **settings}), sound,
                       {"mix": off, **{tone: {**step_levels((patterns or {}).get(tone, "")), **(layers or {}).get(tone, {})}
                                       for tone in set(patterns or {}) | set(layers or {})}})


GROOVE_007, AUTO_TRANCE_2, SWEET_80S = "87.72.46", "87.72.49", "87.72.48"
CLAVI_1, SLAP_BASS, PERC_ORGAN_1, HOUSECHORD, SOFT_SYNBASS, POP_ORGAN_1 = (
    "87.65.33", "87.66.53", "87.64.116", "87.67.92", "87.66.95", "87.64.122")
JUNO_106_BASS, SAWS_80S = "87.66.96", "87.69.51"
ELECTRO_DISCO, COMPUSONIC_1, JUNO_POLY, SQUARE_BASS, SAW_MG_BASS_1, SUB_SONIC, HARPSICHORD = (
    "87.72.45", "87.72.51", "87.69.43", "87.66.84", "87.66.83", "87.67.1", "121.0.7")
SH_2_LEAD, PURE_WURLY_1, DARKNESS_SIDE = "87.69.16", "87.64.49", "87.71.35"


def funk_groove(presets):
    """Funk, one key, 100 bpm: a bar that plays itself from the note held.
    Drums Roland's own, Groove 007's syncopated kick and snare, dry. Slap
    Bass one line: the root, the fifth popped, the seventh and the minor
    third walking back, with rests. Clavi 1 a single-note riff against it
    in sixteenths, through a touch wah (Auto Wah). Perc Organ 1 held under
    it all."""
    keys = base(presets, 100, (ROOM_1, 30, 20))
    fx(keys, "effect-1", AUTO_WAH, {1: 45, 2: 70, 3: 100, 8: 0})
    drums = roland_drums(presets, GROOVE_007, (3, 4), reverb_send=0)
    bass = stock(presets, SLAP_BASS, [0, None, None, 0, None, None, 7, None, 0, None, -2, None, 3, 2, 0, None],
                 "1/16", reverb_send=0)
    clav = stock(presets, CLAVI_1, [None, None, 7, 5, None, 7, None, 3, None, None, 7, 5, None, 3, 5, None],
                 "1/32", tones=(2, 3), effect=EFFECT_1, reverb_send=10)  # not its key-off thump
    organ = play(presets, PERC_ORGAN_1, level=70, reverb_send=30)
    return made("funk-groove", "Funk Groove", keys, [drums, bass, clav, organ])


def house_groove(presets):
    """House, one key, 124 bpm: Auto Trance2's kick on every beat and its
    hats, as Roland made them. Housechord, the minor chord stab house was
    built on, on a syncopated rhythm into a dotted-eighth delay (Effect
    1). Soft SynBass bouncing on the offbeats, up to the minor third and
    the fifth. Pop Organ 1 held quietly under it."""
    keys = base(presets, 124, (HALL_1, 80, 45))
    time = ms(0.75, 124)
    fx(keys, "effect-1", DELAY_, {1: time, 4: time, 9: 30, 13: 25})
    drums = roland_drums(presets, AUTO_TRANCE_2, (3, 4), reverb_send=15)
    stabs = stock(presets, HOUSECHORD, "X..x..x...X..x..", "1/8", effect=EFFECT_1, reverb_send=40)
    bass = stock(presets, SOFT_SYNBASS, [None, None, 0, None, None, None, 0, 0, None, None, 3, None, None, None, 5,
                                        None], "1/8", tones=(1, 3), reverb_send=0)  # one of its two MC Basses
    organ = play(presets, POP_ORGAN_1, level=55, reverb_send=50)
    return made("house-groove", "House Groove", keys, [drums, stabs, bass, organ])


def synthwave_arp(presets):
    """Synthwave, one key, 100 bpm: Sweet 80s's kick and snare as Roland
    made them. JUNO-106 Bs pumping eighths (its octave layer as it has
    it). 80s Saws 1, two of its saws, running a minor arpeggio up and down
    in sixteenths through Chorus → Delay. Soft OB Pad held under it."""
    keys = base(presets, 100, (HALL_2, 110, 65), juno=True)
    fx(keys, "effect-1", CHORUS_DELAY, {5: 60, 11: 30})
    drums = roland_drums(presets, SWEET_80S, (1, 4), reverb_send=40)
    bass = stock(presets, JUNO_106_BASS, "X.x.X.x.X.x.X.x.", "1/16", pluck=30, reverb_send=0)
    arp = stock(presets, SAWS_80S, [0, 3, 7, 3] * 2 + [-2, 3, 7, 3] + [-4, 0, 3, 7], "1/16", tones=(1, 4),
                effect=EFFECT_1, chorus_send=60, reverb_send=50)
    pad = play(presets, SOFT_OB_PAD, level=85, reverb_send=70)
    return made("synthwave-arp", "Synthwave Arp", keys, [drums, bass, arp, pad])


def phaser_chop_groove(presets):
    """Four on the floor, one key, 118 bpm ("sounds nice but not like
    disco"): ElectroDisco's own drums, four on the floor
    with an open hat on every offbeat. Square Bass jumping the octave in
    eighths (its triangle layer an octave over its square). JUNO Poly, a
    minor seventh's third and seventh over the bass, chopped on the
    offbeats through a phaser."""
    keys = base(presets, 118, (ROOM_2, 70, 40))
    fx(keys, "effect-1", PHASER_, {0: 2, 3: 4, 5: 100, 7: 80})
    drums = roland_drums(presets, ELECTRO_DISCO, (3, 4), {3: "X.X.X.X.X.X.X.X.", 4: "..X...X...X...X."},
                         reverb_send=15)
    bass = stock(presets, SQUARE_BASS, {1: "X...X...X...X...", 2: "..x...x...x...x."}, "1/16", pluck=25,
                 layers={2: {COARSE: 0}}, reverb_send=0)
    chops = stock(presets, JUNO_POLY, "..x...x...x...x.", "1/32", tones=(1, 2),
                  layers={1: {COARSE: 3}, 2: {COARSE: 10}}, effect=EFFECT_1, reverb_send=35)
    return made("phaser-chop-groove", "Phaser Chop Groove", keys, [drums, bass, chops])


def drum_and_bass_groove(presets):
    """Jungle, one key, 172 bpm: Compusonic 1's kick, snare and hats played
    as a break in the Amen's shape, loud and busy: the kick on one, its
    and, and pushing round three; the snare on two and four with a roll
    between and ghosts round it, a sine under it for crack; hats with
    ghosts in sixteenths. A Reese bass held under it: Saw&MG Bass1's detuned
    saws over Sub Sonic."""
    keys = base(presets, 172, (ROOM_2, 60, 35))
    snare = "....X..x.xgXX.gx"  # two and four, the roll between, ghosts round them
    drums = roland_drums(presets, COMPUSONIC_1, (1, 2, 3, 4), {
        2: "X.X...x...XX..x.", 1: snare, 3: "x.xgx.xgx.xgx.xg", 4: snare}, {
        2: {LFO2_PITCH: 0, LFO2_FILTER: 0},  # the kick full and still, not swept by its steps
        1: {LFO1_RATE: lfo_note("1/8")},  # the snare's noise let ring
        3: {STEP_TYPE: 0},  # its hats stepped, not sloped into each other
        4: {COARSE: 12, LFO2_PITCH: 0, LFO2_FILTER: 0, 0x00: 100}},  # a sine under the snare: its crack
        reverb_send=15)
    reese = play(presets, SAW_MG_BASS_1, level=100, reverb_send=10)
    sub = play(presets, SUB_SONIC, level=110, reverb_send=0)
    return made("drum-and-bass-groove", "Drum and Bass Groove", keys, [drums, reese, sub])


def trip_hop_groove(presets):
    """Trip-hop, one key, 76 bpm, after Massive Attack and Portishead: a
    slow, heavy break over two bars, its steps eighths: Groove 007's kick
    (its pitch and filter left still) and its snare, fattened and let
    ring, ghosts round it; Compusonic 1's hats, quiet. A Harpsichord riff
    in the minor, sparse, ringing; Sub Sonic a slow line under it; a dark
    theremin-like lead (SH-2 Lead) gliding far back; DarknessSide held
    under it all; on worn vinyl (Lo-fi Noise), in a long hall."""
    keys = base(presets, 76, (HALL_2, 100, 75))  # a long hall: ambient ("a little bit more ambient")
    fx(keys, "effect-1", LO_FI_NOISE, {0: 1, 1: 1, 2: 10, 5: 15, 6: 0, 8: 60})
    half = {LFO2_RATE: lfo_note("2/1")}  # a step an eighth, the pattern two bars
    drums = roland_drums(presets, GROOVE_007, (3, 4), {3: "X..x..XgX.x..xg.", 4: "..X...Xg..X..gX."}, {
        3: {**half, LFO2_PITCH: 0, LFO2_FILTER: 0, CUTOFF_: 70},
        4: {**half, COARSE: 0, LFO2_FILTER: 0, LFO1_RATE: lfo_note("1/4")}}, effect=EFFECT_1, reverb_send=45)
    hats = roland_drums(presets, COMPUSONIC_1, (3,), {3: "x.g.x.g.x.g.x.gx"}, {3: {**half, STEP_TYPE: 0}}, level=90, reverb_send=30)
    harpsi = stock(presets, HARPSICHORD, [0, None, None, 3, None, None, 2, None, 0, None, None, -2, None, None, None,
                                          None], "1/2", layers={1: half}, effect=EFFECT_1, reverb_send=70)
    sub = stock(presets, SUB_SONIC, [0, None, None, None, None, None, 0, None, -2, None, None, None, -4, None, -2,
                                     None], "1/2", tones=(1,), layers={1: half}, level=110, reverb_send=0)
    ghost = [-12, -12, -10, -9, -9, -9, -10, -12, -12, -12, -14, -14, -15, -14, -12, -12]  # an octave up, slow
    theremin = stock(presets, SH_2_LEAD, [note + 12 for note in ghost], tones=(1,), wide=True, layers={1: {
        **half, STEP_TYPE: SLOPES, LFO1_WAVE: TRIANGLE, LFO1_RATE: lfo_note("1/8T"), LFO1_PITCH: 12,
        LFO1_AMP: 0, CUTOFF_: 45}}, level=75, effect=EFFECT_1, reverb_send=110)
    pad = play(presets, DARKNESS_SIDE, level=70, reverb_send=100)
    return made("trip-hop-groove", "Trip-Hop Groove", keys, [drums, hats, harpsi, sub, theremin, pad])


def hide_groove(presets):
    """After Dorian Concept's "Hide" (its demo "Fooling around on Yamaha
    CS01"), one key, 92 bpm: SH-2 Lead (the Hide Lead's CS-01) playing
    fast Dorian runs, sixteen notes in three beats, each its own attack,
    so the line turns over against the bar and comes back round.
    Pure Wurly 1 stabbing a minor ninth's third and seventh. Drums
    broken: ElectroDisco's kick in eighths over two bars, off the grid,
    its noise a snare with ghosts. Sub Sonic held under it."""
    keys = base(presets, 92, (ROOM_2, 80, 45))
    fx(keys, "effect-1", CHORUS, {})
    drums = roland_drums(presets, ELECTRO_DISCO, (3, 4), {3: "X..X..X.X...X.x.", 4: "....X..g.g..X..g"},
                         reverb_send=25)
    wurly = stock(presets, PURE_WURLY_1, "..X..x.....X..x.", "1/8", tones=(1, 2), layers={
        1: {COARSE: 3}, 2: {COARSE: 10}}, effect=EFFECT_1, reverb_send=40)
    edit_layers(  # both at every velocity, not each its own band
wurly, PURE_WURLY_1, {"mix": {VELOCITY_LOW + 9 * (tone - 1): 1 for tone in (1, 2)}
                                     | {VELOCITY_HIGH + 9 * (tone - 1): 127 for tone in (1, 2)}})
    # Dorian runs: up the arpeggio, a leap, down the scale and back; a step a
    # dotted 32nd, the line three beats long, so it turns over against the bar
    line = [0, 3, 7, 10, 12, 10, 9, 7, 5, 3, 2, 0, -2, 0, 3, 5]
    lead = stock(presets, SH_2_LEAD, line, "1/32D", tones=(1,), wide=True, pluck=20, layers={1: {
        LFO2_RATE: lfo_note("1/2D")}}, effect=EFFECT_1, reverb_send=45)
    sub = play(presets, SUB_SONIC, level=80, reverb_send=0)
    return made("hide-groove", "Wonky Synth Groove", keys, [drums, wurly, lead, sub])


def with_red_pad(presets, preset, change):
    """A copy of one of the app's presets with the red pad on an effect,
    a draft to hear before the preset itself changes."""
    copied = copy.deepcopy(presets[preset])
    keys = copied["setup"]["keyboard"]
    change(keys, copied["setup"]["parts"])
    return made(f"{preset}-red-pad", f"{copied['name']}, Red Pad", keys, copied["setup"]["parts"])


def wobble_bass_pad(presets):
    """Wobble Bass, the red pad speeding its filter's wobble (Rate)."""
    return with_red_pad(presets, "wobble-bass", lambda keys, parts: pad_on(keys, "effect-1", [(3, 40)]))


def supersaw_lead_pad(presets):
    """Supersaw Lead, the red pad closing a filter after its delay, a
    build-up's sweep."""
    return with_red_pad(presets, "supersaw-lead", lambda keys, parts: effect(
        keys, "keyboard-effect", SUPER_FILTER, DJ_FILTER, pad=SWEEP_DOWN))


SOUNDS = [split_moon_safari, stab_good_life, organ_trio, clav_and_slap, bossa_split, lo_fi_keys,
          beat_and_bass, ballad_ep, choir_and_strings, kalimba_drops, gated_saw_pad, talking_lead, dub_split,
          flash_light_split, g_funk_split, chameleon_bass, ob_brass, axel_f_split, nightcall_split,
          da_funk_lead, dub_techno_chord, the_bells, oxygene_strings, ascent_pad, theremin_lead,
          teardrop_split, warped_tape_synth, dubstep_wobble, dub_techno_groove, funk_groove, house_groove, synthwave_arp, phaser_chop_groove, drum_and_bass_groove,
    trip_hop_groove, hide_groove, wobble_bass_pad, supersaw_lead_pad]


# Checks and writing --------------------------------------------------------


def settle(song):
    """"same" as the last clip written in its lane, an empty slot passed
    over (it had copied the silence, a lane left quiet where it was meant
    back in: Drum and Bass's pad, Liquid Funk's Rhodes and five more, 30
    Dec); no trailing empty slots or names."""
    for track in song["tracks"]:
        clips = []
        for each in track["clips"]:
            if each == "same":
                [each] = [c for c in clips if c != EMPTY][-1:] or [EMPTY]
                assert each != EMPTY, "\"same\" with no clip before it in its lane"
                each = copy.deepcopy(each)
            clips.append(each)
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
        keys = sounding(setup["parts"][index]) if sound.startswith(("86.", "120.")) else None
        for each in track["clips"]:
            end = each["bars"] * BAR
            assert 1 <= each["bars"] <= 8, f"{name}: {each['bars']} bars"
            for tick, note, velocity in each["notes"]:
                assert 0 <= tick < end and 0 <= note <= 127 and 0 <= velocity <= 127, (name, tick, note)
                if keys is not None and velocity:
                    assert note in keys, f"{name}: key {note} is silent on {sound}"
            if keys is not None:  # a drum struck again while it's held, or twice at once: a flam (29 Dec)
                held_, last = set(), {}
                for tick, note, velocity in each["notes"]:
                    if not velocity:
                        held_.discard(note)
                        continue
                    assert note not in held_, f"{name}, {each.get('name')}: key {note} struck again at {tick} while held"
                    assert tick - last.get(note, -99) > 2, f"{name}, {each.get('name')}: key {note} twice at {tick}"
                    held_.add(note)
                    last[note] = tick


# Each backing track its own band (29 Dec, "some of them sound a bit
# samey"): no bass or chord sound in two tracks. The drums (part 0) and the
# sound on the keys may repeat. The jazz tracks, Blues Shuffle, Boom Bap and
# Neo-Soul wait for the next round (status.md).
WAITING = {"backing-blues-shuffle", "backing-boom-bap", "backing-neo-soul"}


def distinct(presets):
    """The backing tracks' bass and chord sounds that two tracks share
    (drums, the keys' and the tracks still WAITING aside), listed: allowed,
    a different one preferred where it sounds as good (D-78)."""
    owner, clashes = {}, []
    for preset in presets:
        if preset["kind"] != "backing" or preset["id"] in WAITING:
            continue
        for each in preset["setup"]["parts"][1:]:
            if not each["midi_only"]:
                continue
            other = owner.setdefault(each["sound"], preset["name"])
            if other != preset["name"]:
                clashes.append(f"{each['sound']} in {other} and {preset['name']}")
    if clashes:  # allowed, a different one preferred where it sounds as good (D-78)
        print("Backing tracks sharing a sound: " + "; ".join(clashes))


# The one-key grooves: a bar that plays itself from the note held, at a tempo.
GROOVES = {dub_techno_groove, funk_groove, house_groove, synthwave_arp, phaser_chop_groove, drum_and_bass_groove,
           trip_hop_groove, hide_groove}


# What classics.json keeps of a preset this tool writes again: where it
# comes from and whether it's published (a draft until marked, by hand).
# Its name is the tool's: a preset this tool makes is renamed here.
KEPT = ("about", "published")


def kept(there, preset):
    """`preset` as written now, with what classics.json keeps of it."""
    head = {"id": preset["id"], "name": preset["name"], **{k: there[k] for k in KEPT if k in there}}
    return head | {k: v for k, v in preset.items() if k not in head}


def put(presets, preset, at):
    """`preset` in `presets`: in place of the one with its id, with what
    classics.json keeps of it, else new, at `at`. Returns it as put."""
    found = [i for i, p in enumerate(presets) if p["id"] == preset["id"]]
    if found:
        preset = kept(presets[found[0]], preset)
        presets[found[0]] = preset
    else:
        presets.insert(at, preset)
    return preset


def main():
    layout = kits_tool().layout
    text = CLASSICS.read_text()
    classics = json.loads(text)
    assert classics["format"] == "2", "classics.json isn't format 2"
    assert layout(classics) + "\n" == text, "classics.json isn't in the tool's layout"
    presets = json.loads(INGREDIENTS.read_text()) | {p["id"]: p for p in classics["presets"]}
    for make in SONGS:
        preset = make(presets)
        # Its kind is its own attribute, kept with it (D-69).
        preset = {"id": preset["id"], "name": preset["name"], "kind": "backing",
                  **{k: v for k, v in preset.items() if k not in ("id", "name")}}
        if preset["id"] in MIX:
            mix(preset, *MIX[preset["id"]])
        settle(preset["setup"]["song"])
        if preset["id"] in FILLS:
            with_fills(preset, *FILLS[preset["id"]])
            with_ending(preset, FILLS[preset["id"]][0])
        if preset["id"] in TONE:
            toned(preset, TONE[preset["id"]])
        if preset["id"] in KITS:
            kit_edited(preset, KITS[preset["id"]])
        if preset["id"] != "backing-organ-soul-jazz":
            touched(preset)
        for lane in preset["setup"]["song"]["tracks"]:  # a lane with no notes kept as none, as the app keeps it
            if not any(each["notes"] for each in lane["clips"]):
                lane["clips"] = []
        check(preset)
        preset = put(classics["presets"], preset, len(classics["presets"]))
        clips = sum(len(t["clips"]) for t in preset["setup"]["song"]["tracks"])
        print(f"{preset['name']}: {len(preset['setup']['parts'])} parts, {clips} clips")
    for make in SOUNDS:
        preset = make(presets)
        if make in GROOVES:  # named with its tempo, as a song is
            [tempo] = [v["value"] for v in preset["setup"]["keyboard"] if v["setting"] == "tempo"]
            preset["name"] = f"{preset['name']}, {tempo} bpm"
        preset = {"id": preset["id"], "name": preset["name"], "kind": "sound", "setup": preset["setup"]}
        # A new one after the last sound preset: the sounds stay together.
        last = max(i for i, p in enumerate(classics["presets"]) if p["kind"] == "sound")
        preset = put(classics["presets"], preset, last + 1)
        print(f"{preset['name']}: {len(preset['setup']['parts'])} parts")
    distinct(classics["presets"])
    CLASSICS.write_text(layout(classics) + "\n")


if __name__ == "__main__":
    sys.exit(main())
