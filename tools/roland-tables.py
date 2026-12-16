#!/usr/bin/env python3
"""Turns the address tables of Roland's JUNO-DS MIDI Implementation into
shared/tests/fixtures/juno-ds-midi-implementation.txt and -map.txt, the
independent list of where each setting is that the core's tests check its
own tables against.

    curl -LO https://static.roland.com/assets/media/pdf/JUNO-DS_MIDI_Imple_eng02_W.pdf
    python3 -m venv /tmp/v && /tmp/v/bin/pip install pypdf cryptography
    /tmp/v/bin/python tools/roland-tables.py JUNO-DS_MIDI_Imple_eng02_W.pdf

Never edit the fixtures by hand: it's Roland's, not ours."""

import re
import sys

import pypdf

# The first fixture's sections; it's frozen (invariant 30), so sections
# added since go in the second, with the address map.
SECTIONS = ["Patch Common", "Patch TMT (Tone Mix Table)", "Patch Tone", "Drum Tone"]
MORE_SECTIONS = [
    "Setup",
    "System Common",
    "System Controller",
    "Performance Common",
    "Performance Common MFX",
    "Performance Common Chorus",
    "Performance Common Reverb",
    "Performance Part",
    "Performance Zone",
    "Performance Controller",
]
# The blocks inside these, from their start: where each section above is.
BLOCKS = ["System", "Performance (Pattern)", "Patch", "Drum"]
TOP = re.compile(r"\| ([0-9A-F]{2} [0-9A-F]{2} [0-9A-F]{2} [0-9A-F]{2}) \| (.*?)\s*\|$")
INNER = re.compile(r"\|\s+([0-9A-F]{2} [0-9A-F]{2} [0-9A-F]{2}) \| (.*?)\s*\|$")
ROW = re.compile(r"\|#?\s+([0-9A-F]{2}) ([0-9A-F]{2}) \| [0-9a-z ]{9} \| (.*?)\s*(\(-?\d+ - -?\d+\))?\s*\|$")
MORE = re.compile(r"\|\s+\| [0-9a-z ]{9} \| (.*?)\s*(\(-?\d+ - -?\d+\))?\s*\|$")


def section(lines, title):
    start = lines.index("* " + title)
    rows, last = [], None
    for line in lines[start + 1 :]:
        if line.startswith("* "):
            break
        if m := ROW.match(line):
            last = [m[1], m[2], m[3].strip()]
            rows.append(last)
        elif (m := MORE.match(line)) and last and m[1].strip() and not last[2]:
            last[2] = m[1].strip()  # a multi-byte value names itself on its last line
    return rows


def address_map(lines):
    """The keyboard's memory map: where each top-level block starts."""
    end = lines.index("* System")
    return [m.groups() for line in lines[:end] if (m := TOP.match(line))]


def blocks(lines, title):
    """The blocks inside block `title`, each one's start from its start."""
    rows = []
    for line in lines[lines.index("* " + title) + 1 :]:
        if line.startswith("* "):
            break
        if m := INNER.match(line):
            rows.append(m.groups())
    return rows


def main():
    reader = pypdf.PdfReader(sys.argv[1])
    lines = [line.rstrip() for page in reader.pages for line in page.extract_text().split("\n")]
    head = [
        "# Roland's JUNO-DS MIDI Implementation (JUNO-DS_MIDI_Imple_eng02_W.pdf):",
        "# each block's offsets and names, made by tools/roland-tables.py. Never edit.",
    ]
    first = list(head)
    for title in SECTIONS:
        first.append(f"[{title}]")
        first += [f"{hi} {lo} {name}" for hi, lo, name in section(lines, title)]
    more = list(head)
    more.append("[Address map]")
    more += [f"{at} {name}" for at, name in address_map(lines)]
    for title in BLOCKS:
        more.append(f"[Blocks of {title}]")
        more += [f"{at} {name}" for at, name in blocks(lines, title)]
    for title in MORE_SECTIONS:
        more.append(f"[{title}]")
        more += [f"{hi} {lo} {name}" for hi, lo, name in section(lines, title)]
    for name, out in [("", first), ("-map", more)]:
        path = f"shared/tests/fixtures/juno-ds-midi-implementation{name}.txt"
        open(path, "w").write("\n".join(out) + "\n")
        print(path, len(out), "lines")


if __name__ == "__main__":
    main()
