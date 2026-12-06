#!/usr/bin/env python3
"""Writes `catalogue/data/sound-waves.tsv` from the sound index the probe
read (`tools/probes/sounds.py index`): for each sound, the waves its
playing layers use, in layer order, each once (group 1's, as every sound's
are; the left wave of a stereo pair, the right one following from it).

    python3 tools/catalogue/sound_waves.py tools/probes/sound-index.json
"""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "catalogue/data/sound-waves.tsv"


def main():
    index = json.loads(Path(sys.argv[1]).read_text())
    lines = []
    for key in sorted(index, key=lambda k: tuple(map(int, k.split(".")))):
        waves = []
        for layer in index[key]["layers"]:
            if layer["on"] and layer["group"] == 1 and layer["left"] and layer["left"] not in waves:
                waves.append(layer["left"])
        msb, lsb, pc = key.split(".")
        lines.append("\t".join([msb, lsb, pc, " ".join(map(str, waves))]))
    OUT.write_text("\n".join(lines) + "\n")
    print(f"{len(lines)} sounds written to {OUT.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
