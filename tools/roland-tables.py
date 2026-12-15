#!/usr/bin/env python3
"""Turns the address tables of Roland's JUNO-DS MIDI Implementation into
shared/tests/fixtures/juno-ds-midi-implementation.txt, the independent list
of where each setting is that the core's tests check its own tables against.

    curl -LO https://static.roland.com/assets/media/pdf/JUNO-DS_MIDI_Imple_eng02_W.pdf
    python3 -m venv /tmp/v && /tmp/v/bin/pip install pypdf cryptography
    /tmp/v/bin/python tools/roland-tables.py JUNO-DS_MIDI_Imple_eng02_W.pdf

Never edit the fixture by hand: it's Roland's, not ours."""

import re
import sys

import pypdf

SECTIONS = ["Patch Common", "Patch TMT (Tone Mix Table)", "Patch Tone", "Drum Tone"]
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


def main():
    reader = pypdf.PdfReader(sys.argv[1])
    lines = [line.rstrip() for page in reader.pages for line in page.extract_text().split("\n")]
    out = [
        "# Roland's JUNO-DS MIDI Implementation (JUNO-DS_MIDI_Imple_eng02_W.pdf):",
        "# each block's offsets and names, made by tools/roland-tables.py. Never edit.",
    ]
    for title in SECTIONS:
        out.append(f"[{title}]")
        out += [f"{hi} {lo} {name}" for hi, lo, name in section(lines, title)]
    path = "shared/tests/fixtures/juno-ds-midi-implementation.txt"
    open(path, "w").write("\n".join(out) + "\n")
    print(path, len(out), "lines")


if __name__ == "__main__":
    main()
