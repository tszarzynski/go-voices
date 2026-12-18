#!/usr/bin/env python3
"""Writes the presets that make the JUNO-DS's gapped kits whole on the
GO:KEYS: each silent key (on a wave past the 1,045 the GO:KEYS has) given
the nearest wave it has. Into `shared/data/classics.json` (format 2): each
preset's kit bytes, and the settings below, in the preset of that id
already there; the rest are left as they are. A new preset is added in the
app first, so the file has its every value.

    python3 tools/kits/repair.py tools/probes/drum-dumps-20261205-221239.json

The dump (`drums.py dump`) has every byte of each kit, so each change is
kept with what the kit had: Reset puts it back.
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CLASSICS = ROOT / "shared/data/classics.json"
WAVE_FIRST, WAVE_SIZE = 0x21, 0x1D
GROUP_TYPE, GROUP, LEFT, RIGHT = 0x01, 0x02, 0x06, 0x0A

# The waves the kits are built from, group 1, by number (as in
# `catalogue/data/waves.tsv`): never looked up by name.
SYN_TRIANGLE = 621  # Syn Triangle
SINE = 625  # Sine
WHITE_NOISE = 636  # White Noise
TR909_KICK_1 = 740  # TR909 Kick 1
TR909_KICK_2 = 741  # TR909 Kick 2
TR808_KICK = 743  # TR808 Kick
SH32_KICK = 744  # SH32 Kick
ANALOG_SNR = 758  # Analog Snr
TR909_SNR_1 = 759  # TR909 Snr 1
TR909_SNR_2 = 760  # TR909 Snr 2
TR808_SNR_1 = 761  # TR808 Snr 1
TR808_SNR_2 = 762  # TR808 Snr 2
TR808_RIM = 766  # TR808 Rim
TR808_TOM = 776  # TR808 Tom
DEEP_TOM = 777  # Deep Tom
TR808_CHH = 784  # TR808 CHH
NOISE_CHH = 785  # Noise CHH
TR808_OHH = 786  # TR808 OHH
TR606_OHH = 787  # TR606 OHH
ROCK_CRASH = 788  # Rock Crash
RIDE_CYMBAL = 791  # Ride Cymbal
TR808_CLAP_1 = 797  # TR808 Clap 1
TR808_CLAP_2 = 798  # TR808 Clap 2

# The 808 Kit's drums whole, its percussion above (C4 to C6) a long 808.
LONG = {key: None for key in range(60, 85)}

# A lo-fi kit: the 808 Kit's drums (C1 to B3) darker, shorter, less
# exact: a low cutoff, decays at 70 %, a little random pitch; the part
# through the keyboard's Lo-fi compress effect (squashed, fewer bits, dull;
# Lo-fi noise's crackle "gets a bit annoying after a while").
LOFI_KEYS = range(24, 60)


def lofi(tone):
    times = tone[128 + 0x3A:128 + 0x3E]
    return {"filter": "low", "cutoff": 72, "resonance": 0, "random_pitch": 6,
            "amp_times": [times[0], round(times[1] * 0.7), round(times[2] * 0.7), times[3]]}


# Settings of the keyboard's (its effects), as format 2 keeps them: Effect 1
# as Lo-fi compress (Roland's MFX type 57), its settings by Roland's slot.
EFFECT_1 = {"unit": "effect-1"}
SETTINGS = {
    "lo-fi-kit": [
        ({"effect-type": EFFECT_1}, 57),
        ({"effect-setting": {**EFFECT_1, "slot": 0}}, 3),   # pre-filter 4
        ({"effect-setting": {**EFFECT_1, "slot": 1}}, 3),   # Lo-fi 4
        ({"effect-setting": {**EFFECT_1, "slot": 2}}, 1),   # low pass after
        ({"effect-setting": {**EFFECT_1, "slot": 3}}, 11),  # its cutoff
    ],
}

# Each kit's silent keys and the wave each is given, by the preset's id.
REPAIRS = {
    "808-kit-whole": ("86/65/4", {
        35: TR808_KICK, 36: TR808_KICK, 38: TR808_SNR_1, 40: TR808_SNR_2,
        42: TR808_CHH, 44: TR808_CHH, 46: TR808_OHH,
    }),
    # The GO:KEYS has only the 909's kicks and snares: the rest the nearest.
    "909-kit-rebuilt": ("86/65/5", {
        33: TR909_KICK_1, 35: TR909_KICK_1, 36: TR909_KICK_2, 37: TR808_RIM,
        38: TR909_SNR_1, 39: TR808_CLAP_1, 40: TR909_SNR_2, 41: DEEP_TOM,
        42: NOISE_CHH, 43: TR808_TOM, 44: NOISE_CHH, 45: DEEP_TOM,
        46: TR606_OHH, 47: TR808_TOM, 48: DEEP_TOM, 49: ROCK_CRASH,
        50: TR808_TOM, 51: RIDE_CYMBAL,
    }),
    "808-kit-long": ("86/65/4", {
        35: TR808_KICK, 36: TR808_KICK, 38: TR808_SNR_1, 40: TR808_SNR_2,
        42: TR808_CHH, 44: TR808_CHH, 46: TR808_OHH, **LONG,
    }),
    "lo-fi-kit": ("86/65/4", {
        35: TR808_KICK, 36: TR808_KICK, 38: TR808_SNR_1, 40: TR808_SNR_2,
        42: TR808_CHH, 44: TR808_CHH, 46: TR808_OHH,
    }),
    "edm-kit-1-whole": ("86/65/6", {
        36: TR909_KICK_1, 38: ANALOG_SNR, 40: TR808_SNR_2, 51: RIDE_CYMBAL,
    }),
    "drum-and-bs-kit-whole": ("86/65/8", {36: SH32_KICK, 40: TR909_SNR_2}),
}
NAMED = 861  # group 1's last wave the GO:KEYS has

# A key's own settings, by Roland's Drum Tone: where (01 xx is 128 + xx)
# and whether it's written +64 (signed).
KEY = {
    "level": (0x0E, False), "pitch": (0x0F, False), "env_mode": (0x15, False),
    "pitch_depth": (128 + 0x15, True),
    "pitch_times": (128 + 0x19, False),   # 4 times, then 5 levels (signed)
    "pitch_levels": (128 + 0x1D, True),
    "filter": (128 + 0x22, False), "cutoff": (128 + 0x23, False),
    "resonance": (128 + 0x26, False),
    "amp_times": (128 + 0x3A, False),     # 4 times, then levels 1-3
    "amp_levels": (128 + 0x3E, False),
    "one_shot": (128 + 0x41, False),
    "assign": (0x0C, False), "mute_group": (0x0D, False),
    "random_pitch": (0x11, False),
}
FILTERS = {"off": 0, "low": 1, "band": 2, "high": 3}
# A wave's own: switch, coarse and fine (signed), pan, level.
COARSE, FINE, PAN, LEVEL = 0x13, 0x14, 0x15, 0x18

# Keys built afresh, as the 909 made its sounds (see docs/notes/plans/drums.md):
# each its waves (number, coarse, level) and its own settings. A tom is two
# triangles a fifth apart, the fifth quieter, with a breath of noise,
# through a low cutoff, its pitch falling fast; a clap the 808's, band
# passed; hats and cymbals metallic noise, high passed with resonance.
def tom(note):
    return {
        "waves": [(SYN_TRIANGLE, 0, 127), (SYN_TRIANGLE, 7, 90), (WHITE_NOISE, 0, 30)],
        "pitch": note, "filter": "low", "cutoff": 70, "resonance": 10,
        "pitch_depth": 5, "pitch_times": [0, 40, 0, 0], "pitch_levels": [63, 63, 0, 0, 0],
        "amp_times": [0, 70, 0, 0], "amp_levels": [127, 0, 0], "env_mode": 0, "one_shot": 1,
    }


def bass(key):
    """A long 808 on `key`: a sine two octaves down carries the note (it
    lasts as long as the key is held, as the kick sample doesn't), the
    808 kick on top at the same pitch on every key, for the hit. The
    pitch drops a little at the start; a new note cuts the last one."""
    return {
        "name": "808 Bass",
        "waves": [(SINE, -24, 127), (TR808_KICK, 60 - key, 100)],
        "pitch": key, "filter": "off", "assign": 1, "mute_group": 7, "one_shot": 0,
        "pitch_depth": 2, "pitch_times": [0, 20, 0, 0], "pitch_levels": [63, 63, 0, 0, 0],
        "env_mode": 1, "amp_times": [0, 90, 110, 45], "amp_levels": [127, 90, 40],
    }


BUILT = {
    "808-kit-long": {key: bass(key) for key in LONG},
    "909-kit-rebuilt": {
        41: tom(43), 43: tom(45), 45: tom(49), 47: tom(52), 48: tom(55), 50: tom(58),
        37: {"waves": [(TR808_RIM, 3, 127), (SINE, 24, 60)],
             "amp_times": [0, 20, 0, 0], "amp_levels": [127, 0, 0], "env_mode": 0},
        39: {"waves": [(TR808_CLAP_1, 0, 127), (TR808_CLAP_2, 2, 80)],
             "filter": "band", "cutoff": 92, "resonance": 20},
        42: {"waves": [(TR808_CHH, 0, 110), (NOISE_CHH, 0, 90)],
             "filter": "high", "cutoff": 95, "resonance": 40,
             "amp_times": [0, 25, 0, 0], "amp_levels": [127, 0, 0], "env_mode": 0},
        44: {"waves": [(TR808_CHH, -2, 100), (NOISE_CHH, 0, 80)],
             "filter": "high", "cutoff": 92, "resonance": 40,
             "amp_times": [0, 18, 0, 0], "amp_levels": [127, 0, 0], "env_mode": 0},
        46: {"waves": [(TR606_OHH, 0, 120), (WHITE_NOISE, 0, 40)],
             "filter": "high", "cutoff": 90, "resonance": 35,
             "amp_times": [0, 70, 0, 0], "amp_levels": [127, 0, 0], "env_mode": 0},
        49: {"waves": [(ROCK_CRASH, 2, 127)], "filter": "high", "cutoff": 70, "resonance": 15},
        51: {"waves": [(RIDE_CYMBAL, 1, 127)], "filter": "high", "cutoff": 65, "resonance": 15},
    },
}


def nibbles(value):
    return [(value >> shift) & 0x0F for shift in (12, 8, 4, 0)]


def word(tone, at):
    return sum(n << shift for n, shift in zip(tone[at:at + 4], (12, 8, 4, 0)))


def edits(tone, key, wave):
    """The changes giving each silent wave of `tone` wave `wave` (group 1,
    no right wave): every byte of each value written, as the keyboard takes
    them only whole."""
    out = []
    for slot in range(4):
        first = WAVE_FIRST + WAVE_SIZE * slot
        if tone[first] != 1 or word(tone, first + LEFT) <= NAMED:
            continue
        new = {first + GROUP_TYPE: 0}
        for at, value in ((GROUP, 1), (LEFT, wave), (RIGHT, 0)):
            new.update(zip(range(first + at, first + at + 4), nibbles(value)))
        out += [{"block": key, "index": index, "value": value, "was": tone[index]}
                for index, value in sorted(new.items())]
    return out


def built(tone, key, recipe):
    """The changes that build key `key` from `recipe`: its waves in order
    (the rest switched off), then its own settings. Every byte of a wave's
    number is written, as the keyboard takes it only whole; a byte already
    as wanted is left out otherwise."""
    new = {}
    for slot in range(4 if recipe["waves"] is not None else 0):
        first = WAVE_FIRST + WAVE_SIZE * slot
        if slot >= len(recipe["waves"]):
            new[first] = 0
            continue
        wave, coarse, level = recipe["waves"][slot]
        whole = {first: 1, first + GROUP_TYPE: 0, first + COARSE: 64 + coarse,
                 first + FINE: 64, first + PAN: 64, first + LEVEL: level}
        for at, value in ((GROUP, 1), (LEFT, wave), (RIGHT, 0)):
            whole.update(zip(range(first + at, first + at + 4), nibbles(value)))
        new.update(whole)
    for setting, value in recipe.items():
        if setting == "waves":
            continue
        if setting == "name":
            new.update(enumerate(value.ljust(12)[:12].encode("ascii")))
            continue
        index, signed = KEY[setting]
        values = value if isinstance(value, list) else [FILTERS.get(value, value)]
        for offset, each in enumerate(values):
            new[index + offset] = each + 64 if signed else each
    # A byte as wanted is left out, but a wave's number goes whole if any
    # of its four bytes changes.
    keep = {index for index, value in new.items() if value != tone[index]}
    for slot in range(4):
        for at in (GROUP, LEFT, RIGHT):
            start = WAVE_FIRST + WAVE_SIZE * slot + at
            word_bytes = set(range(start, start + 4))
            if keep & word_bytes:
                keep |= word_bytes & set(new)
    return [{"block": key, "index": index, "value": new[index], "was": tone[index]}
            for index in sorted(keep)]


def layout(value, depth=0):
    """As the file is laid out: indented by one, each kept value, kit byte
    and looper note on a line of its own."""
    pad, inner = " " * depth, " " * (depth + 1)
    if isinstance(value, dict) and ("setting" in value or "block" in value):
        return json.dumps(value, ensure_ascii=False)
    if isinstance(value, dict) and value:
        items = [f"{inner}{json.dumps(k)}: {layout(v, depth + 1)}" for k, v in value.items()]
        return "{\n" + ",\n".join(items) + "\n" + pad + "}"
    if isinstance(value, list) and value and all(isinstance(v, int) for v in value):
        return json.dumps(value)  # a looper note: [tick, note, velocity]
    if isinstance(value, list) and value:
        items = [inner + layout(v, depth + 1) for v in value]
        return "[\n" + ",\n".join(items) + "\n" + pad + "]"
    return json.dumps(value, ensure_ascii=False)


def main():
    dumps = json.loads(Path(sys.argv[1]).read_text())
    classics = json.loads(CLASSICS.read_text())
    assert classics["format"] == "2", "classics.json isn't format 2"
    by_id = {preset["id"]: preset for preset in classics["presets"]}
    for id_, (address, repairs) in REPAIRS.items():
        keys = dumps[address]["keys"]
        kit = []
        for key, wave in repairs.items():
            recipe = BUILT.get(id_, {}).get(key)
            if recipe:
                kit += built(keys[str(key)], key, recipe)
                continue
            found = edits(keys[str(key)], key, wave)
            if not found:
                sys.exit(f"{id_}: key {key} has no silent wave")
            kit += found
        if id_ == "lo-fi-kit":
            for key in LOFI_KEYS:
                tone = keys[str(key)]
                if bytes(tone[:12]).strip(b" \0"):
                    ours = {(e["block"], e["index"]) for e in kit}
                    kit += [e for e in built(tone, key, {"waves": None, **lofi(tone)})
                            if (e["block"], e["index"]) not in ours]
        kit.sort(key=lambda edit: (edit["block"], edit["index"]))  # as the app keeps them
        preset = by_id.get(id_)
        if preset is None:
            sys.exit(f"{id_}: not in classics.json; add it in the app first")
        part = preset["setup"]["parts"][0]
        if part["sound"] != address.replace("/", "."):
            sys.exit(f"{id_}: plays {part['sound']}, not {address}")
        part["kit"] = [{**edit, "block": {"key": edit["block"]}} for edit in kit]
        keyboard = preset["setup"]["keyboard"]
        for setting, value in SETTINGS.get(id_, []):
            found = [kept for kept in keyboard if kept["setting"] == setting]
            if not found:
                sys.exit(f"{id_}: no {setting} kept")
            found[0]["value"] = value
        print(f"{id_}: {len(repairs)} keys, {len(kit)} bytes")
    CLASSICS.write_text(layout(classics) + "\n")


if __name__ == "__main__":
    main()
