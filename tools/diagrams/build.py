"""The docs' diagrams of how a note travels through the GO:KEYS.

Each diagram is drawn here from boxes and arrows, in the docs' own colours
and type (`style-guide.md`, D-42). Running it writes, for each:
- `tools/diagrams/<slug>.html`: a page for the diagram-design plugin's
  checks and previews;
- `docs/assets/diagrams/<slug>.svg`: the SVG the docs page includes inline.

    python3 tools/diagrams/build.py
"""

from __future__ import annotations

from dataclasses import dataclass
from html import escape
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HTML_DIR = ROOT / "tools" / "diagrams"
SVG_DIR = ROOT / "docs" / "assets" / "diagrams"

# The docs' tokens (docs/stylesheets/go-keys.css).
PAPER = "#1C1C1C"
PANEL = "#272727"
CONTROL = "#353535"
INSET = "#141414"
INK = "#E4E4E4"
MUTED = "#A3A3A3"
SOFT = "#8A8A8A"
ACCENT = "#FF6666"
ACCENT_FILL = "#5A1E21"  # gv-red at 0.28 over the paper, opaque so lines stay behind
SANS = "'Space Grotesk', system-ui, sans-serif"
MONO = "'JetBrains Mono', ui-monospace, monospace"

WIDTH = 752
RADIUS = 4
CORNER = 8

FILLS = {
    "stage": CONTROL,
    "focal": ACCENT_FILL,
    "input": INSET,
    "quiet": PANEL,
}


@dataclass
class Box:
    x: float
    y: float
    w: float
    h: float
    name: str
    sub: str = ""
    kind: str = "stage"
    tag: str = ""

    @property
    def right(self) -> float:
        return self.x + self.w

    @property
    def bottom(self) -> float:
        return self.y + self.h

    @property
    def cx(self) -> float:
        return self.x + self.w / 2

    @property
    def cy(self) -> float:
        return self.y + self.h / 2

    def svg(self) -> str:
        quiet = self.kind == "quiet"
        name_color = MUTED if quiet else INK
        sub_color = SOFT if quiet else MUTED
        parts = [
            f'<rect x="{self.x}" y="{self.y}" width="{self.w}" height="{self.h}" '
            f'rx="{RADIUS}" fill="{FILLS[self.kind]}"/>'
        ]
        lines = 1 + bool(self.sub) + bool(self.tag)
        top = self.cy - (lines - 1) * 9.5
        if self.tag:
            parts.append(text(self.cx, top + 3, self.tag, size=10, weight=600,
                              color=ACCENT if self.kind == "focal" else SOFT, spacing=0.12))
            top += 16
        parts.append(text(self.cx, top + 6, self.name, size=17, weight=600, color=name_color))
        if self.sub:
            parts.append(text(self.cx, top + 24, self.sub, size=14, color=sub_color))
        return "\n".join(parts)


def text(x, y, value, *, size, weight=400, color=INK, anchor="middle", spacing=0.0, mono=False):
    family = MONO if mono else SANS
    track = f' letter-spacing="{spacing}em"' if spacing else ""
    value = value.upper() if spacing else value
    return (
        f'<text x="{x}" y="{y}" text-anchor="{anchor}" font-family="{family}" '
        f'font-size="{size}" font-weight="{weight}" fill="{color}"{track}>{escape(value)}</text>'
    )


def path(points, *, color=MUTED, marker="arrow", dashed=False):
    """An orthogonal line through `points`, its corners rounded."""
    d = [f"M {points[0][0]} {points[0][1]}"]
    for i in range(1, len(points) - 1):
        (px, py), (cx, cy), (nx, ny) = points[i - 1], points[i], points[i + 1]
        r_in = min(CORNER, abs(cx - px) + abs(cy - py)) / max(abs(cx - px) + abs(cy - py), 1)
        r_out = min(CORNER, abs(nx - cx) + abs(ny - cy)) / max(abs(nx - cx) + abs(ny - cy), 1)
        ax, ay = cx - (cx - px) * r_in, cy - (cy - py) * r_in
        bx, by = cx + (nx - cx) * r_out, cy + (ny - cy) * r_out
        d.append(f"L {ax:g} {ay:g} Q {cx:g} {cy:g} {bx:g} {by:g}")
    d.append(f"L {points[-1][0]:g} {points[-1][1]:g}")
    dash = ' stroke-dasharray="4,3"' if dashed else ""
    return (
        f'<path d="{" ".join(d)}" fill="none" stroke="{color}" stroke-width="1.5"{dash} '
        f'marker-end="url(#{{slug}}-{marker})"/>'
    )


def label(x, y, value, *, anchor="middle"):
    """An arrow's label on an opaque mask, off its line."""
    width = len(value) * 8.2 + 10
    left = x - width / 2 if anchor == "middle" else x if anchor == "start" else x - width
    tx = left + width / 2
    return (
        f'<rect x="{left:g}" y="{y - 11}" width="{width:g}" height="16" fill="{PAPER}"/>\n'
        + text(tx, y + 1, value, size=12, weight=500, color=MUTED, spacing=0.06)
    )


def caption(x, y, value, *, anchor="start", color=MUTED):
    return text(x, y, value, size=15, color=color, anchor=anchor)


@dataclass
class Diagram:
    slug: str
    title: str
    desc: str
    height: int
    body: list[str]

    def svg(self) -> str:
        markers = "\n".join(
            f'<marker id="{self.slug}-{name}" markerWidth="8" markerHeight="6" refX="7" refY="3" '
            f'orient="auto"><polygon points="0 0, 8 3, 0 6" fill="{color}"/></marker>'
            for name, color in (("arrow", MUTED), ("arrow-accent", ACCENT))
        )
        body = "\n".join(self.body).replace("{slug}", self.slug)
        return (
            f'<svg class="gv-diagram" viewBox="0 0 {WIDTH} {self.height}" '
            f'xmlns="http://www.w3.org/2000/svg" role="img" '
            f'aria-labelledby="{self.slug}-title {self.slug}-desc">\n'
            f'<title id="{self.slug}-title">{escape(self.title)}</title>\n'
            f'<desc id="{self.slug}-desc">{escape(self.desc)}</desc>\n'
            f"<defs>\n{markers}\n</defs>\n"
            f'<rect width="100%" height="100%" fill="{PAPER}"/>\n{body}\n</svg>\n'
        )

    def html(self) -> str:
        return f"""<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>{escape(self.title)}</title>
  <style>
    @font-face {{ font-family: "Space Grotesk"; src: url("../../docs/assets/fonts/SpaceGrotesk-Variable.woff2") format("woff2"); font-weight: 300 700; }}
    @font-face {{ font-family: "JetBrains Mono"; src: url("../../docs/assets/fonts/JetBrainsMono-Variable.woff2") format("woff2"); font-weight: 100 800; }}
    body {{ margin: 0; padding: 2rem; background: {PAPER}; color: {INK}; font-family: {SANS}; }}
    h1 {{ font-size: 1.4rem; font-weight: 600; margin: 0 0 1rem; }}
    .diagram-container {{ width: 100%; overflow-x: auto; }}
    svg {{ width: 100%; min-width: {WIDTH}px; display: block; }}
    @media print {{ .diagram-container {{ overflow-x: visible; }} svg {{ min-width: 0; }} }}
  </style>
</head>
<body>
  <h1>{escape(self.title)}</h1>
  <div class="diagram-container">
{self.svg()}  </div>
</body>
</html>
"""


def overview() -> Diagram:
    widths, gap, y, h = [80, 100, 100, 100, 156, 80], 24, 40, 56
    xs = [8 + sum(widths[:i]) + i * gap for i in range(6)]
    names = [
        ("Key", "", "input"),
        ("Parts", "", "stage"),
        ("Layers", "", "stage"),
        ("Effects", "", "stage"),
        ("Chorus, reverb", "", "stage"),
        ("Out", "", "quiet"),
    ]
    boxes = [Box(x, y, w, h, n, s, k) for x, w, (n, s, k) in zip(xs, widths, names)]
    moves = Box(xs[2] - 28, 140, 156, h, "LFOs, red pad", "", "stage")
    body = [path([(a.right, a.cy), (b.x, b.cy)]) for a, b in zip(boxes, boxes[1:])]
    body.append(path([(moves.cx, moves.y), (moves.cx, boxes[2].bottom)]))
    body.append(label(moves.cx + 10, 122, "moves", anchor="start"))
    body += [b.svg() for b in [*boxes, moves]]
    return Diagram(
        "sound-path",
        "How a note travels through the GO:KEYS",
        "A key plays parts; each part's sound plays its layers, which LFOs and the red pad "
        "move; then the effects, the chorus and reverb, and out.",
        208,
        body,
    )


def parts() -> Diagram:
    key = Box(12, 52, 96, 56, "Key", "you play", "input")
    keys = Box(148, 52, 168, 56, "On its keys?", "its range of keys", "stage")
    heard = Box(356, 52, 184, 56, "Heard?", "not muted", "stage")
    plays = Box(580, 52, 160, 56, "Plays", "at its level", "focal")
    silent = Box(148, 172, 392, 52, "Silent", "this part only", "quiet")
    body = [
        caption(12, 24, "Every part checks each key on its own:"),
        path([(key.right, key.cy), (keys.x, keys.cy)]),
        path([(keys.right, keys.cy), (heard.x, heard.cy)]),
        path([(heard.right, heard.cy), (plays.x, plays.cy)], color=ACCENT, marker="arrow-accent"),
        path([(keys.cx, keys.bottom), (keys.cx, silent.y)]),
        path([(heard.cx, heard.bottom), (heard.cx, silent.y)]),
        label(keys.right + 20, keys.cy - 10, "yes"),
        label(heard.right + 20, heard.cy - 10, "yes"),
        label(keys.cx + 10, 144, "no", anchor="start"),
        label(heard.cx + 10, 144, "no", anchor="start"),
    ]
    body += [b.svg() for b in (key, keys, heard, plays, silent)]
    return Diagram(
        "which-parts",
        "Which parts a key plays",
        "Each part plays a key only if the key is within its keys, it isn't muted, and no "
        "other part is soloed.",
        236,
        body,
    )


def layers() -> Diagram:
    note = Box(12, 130, 96, 64, "Note", "key, velocity", "input")
    rows = [
        ("Layer 1", "on, in its ranges", "stage"),
        ("Layer 2", "too soft for its velocities", "quiet"),
        ("Layer 3", "switched off", "quiet"),
        ("Layer 4", "on, in its ranges", "stage"),
    ]
    ys = [40, 104, 168, 232]
    layer_boxes = [Box(180, y, 240, 52, n, s, k) for y, (n, s, k) in zip(ys, rows)]
    sound = Box(540, 130, 200, 64, "The sound", "on to the part's effects", "focal")
    attach = [note.y + note.h * k / 5 for k in range(1, 5)]
    turns = [128, 144, 144, 128]
    body = [caption(180, 24, "A layer sounds when it's on and the note is in its keys and velocities:")]
    for a, turn, layer in zip(attach, turns, layer_boxes):
        body.append(path([(note.right, a), (turn, a), (turn, layer.cy), (layer.x, layer.cy)]))
    ins = [sound.y + sound.h / 3, sound.y + sound.h * 2 / 3]
    for layer, a, turn in ((layer_boxes[0], ins[0], 480), (layer_boxes[3], ins[1], 480)):
        body.append(path([(layer.right, layer.cy), (turn, layer.cy), (turn, a), (sound.x, a)]))
    body += [b.svg() for b in (note, *layer_boxes, sound)]
    return Diagram(
        "layers",
        "A sound's four layers",
        "A note reaches all four layers; only those switched on, with the note in their keys "
        "and velocities, sound together.",
        296,
        body,
    )


def inside_layer() -> Diagram:
    w, gap, y, h = 120, 32, 40, 56
    xs = [12 + i * (w + gap) for i in range(5)]
    row = [
        Box(xs[0], y, w, h, "Wave", "the recording", "stage"),
        Box(xs[1], y, w, h, "Pitch", "Coarse, Fine", "stage"),
        Box(xs[2], y, w, h, "Filter", "Cutoff", "stage"),
        Box(xs[3], y, w, h, "Amp", "Level, Pan", "stage"),
        Box(xs[4], y, w, h, "Effects", "the part's", "quiet"),
    ]
    envelopes = [Box(b.x, 140, w, 52, "Envelope", "Depth", "stage") for b in row[1:3]]
    envelopes.append(Box(row[3].x, 140, w, 52, "Envelope", "Depth", "stage"))
    body = [path([(a.right, a.cy), (b.x, b.cy)]) for a, b in zip(row, row[1:])]
    body += [path([(e.cx, e.y), (e.cx, row[i + 1].bottom)]) for i, e in enumerate(envelopes)]
    body.append(label(envelopes[0].cx + 10, 122, "shapes", anchor="start"))
    body += [b.svg() for b in (*row, *envelopes)]
    return Diagram(
        "inside-layer",
        "Inside a layer",
        "A layer's wave goes through pitch, filter and amp, each shaped over the note by its "
        "envelope, then on to the part's effects.",
        204,
        body,
    )


def modulation() -> Diagram:
    ys = [40, 104, 168, 232]
    sources = [
        Box(12, y, 168, 52, n, s, "stage")
        for y, (n, s) in zip(ys, [
            ("LFO 1", "a wave, or steps"),
            ("LFO 2", "a wave, or steps"),
            ("Red pad", "Target 1–4"),
            ("Other routes", "from velocity"),
        ])
    ]
    depth = Box(288, 114, 176, 96, "Depth", "at 0, nothing moves", "focal")
    targets = [
        Box(572, y, 168, 52, n, "", "stage")
        for y, n in zip(ys, ["Pitch", "Filter", "Amp", "Pan, and more"])
    ]
    ins = [depth.y + depth.h * k / 5 for k in range(1, 5)]
    body = [
        text(sources[0].cx, 24, "what moves", size=11, weight=600, color=SOFT, spacing=0.12),
        text(targets[0].cx, 24, "what it moves", size=11, weight=600, color=SOFT, spacing=0.12),
    ]
    for source, a, turn in zip(sources, ins, [240, 208, 208, 240]):
        body.append(path([(source.right, source.cy), (turn, source.cy), (turn, a), (depth.x, a)]))
    for target, a, turn in zip(targets, ins, [496, 528, 528, 496]):
        body.append(path([(depth.right, a), (turn, a), (turn, target.cy), (target.x, target.cy)]))
    body += [b.svg() for b in (*sources, depth, *targets)]
    return Diagram(
        "modulation",
        "What moves a layer",
        "The LFOs, the red pad and other routes move a layer's pitch, filter, amp or pan, each "
        "by its own depth; at 0 nothing moves.",
        296,
        body,
    )


def effects_split() -> Diagram:
    ins = [
        Box(12, 40, 152, 52, "Parts", "set to Effect 1", "input"),
        Box(12, 112, 152, 52, "Parts", "set to Effect 2", "input"),
        Box(12, 184, 152, 52, "Parts", "set to None", "input"),
    ]
    one = Box(208, 40, 120, 52, "Effect 1", "", "stage")
    two = Box(208, 112, 120, 52, "Effect 2", "", "stage")
    three = Box(372, 94, 120, 88, "Effect 3", "every part", "stage")
    sends = Box(536, 110, 104, 56, "Chorus", "and reverb", "stage")
    out = Box(664, 110, 76, 56, "Out", "", "quiet")
    at = [three.y + three.h * k / 4 for k in range(1, 4)]
    body = [
        path([(ins[0].right, ins[0].cy), (one.x, one.cy)]),
        path([(ins[1].right, ins[1].cy), (two.x, two.cy)]),
        path([(one.right, one.cy), (344, one.cy), (344, at[0]), (three.x, at[0])]),
        path([(two.right, at[1]), (three.x, at[1])]),
        path([(ins[2].right, ins[2].cy), (356, ins[2].cy), (356, at[2]), (three.x, at[2])]),
        path([(three.right, sends.cy), (sends.x, sends.cy)]),
        path([(sends.right, out.cy), (out.x, out.cy)]),
    ]
    body += [b.svg() for b in (*ins, one, two, three, sends, out)]
    return Diagram(
        "effects-split",
        "Effects wired Split",
        "Split: each part goes through Effect 1 or Effect 2, or neither; then every part through "
        "Effect 3, the chorus and reverb.",
        248,
        body,
    )


def effects_chain() -> Diagram:
    w, gap = 112, 32
    xs = [36 + i * (w + gap) for i in range(5)]
    chain = [
        Box(xs[0], 132, w, 52, "Effect 1", "", "stage"),
        Box(xs[1], 132, w, 52, "Effect 2", "", "stage"),
        Box(xs[2], 132, w, 52, "Effect 3", "", "stage"),
        Box(xs[3], 132, w, 52, "Chorus", "and reverb", "stage"),
        Box(xs[4], 132, w, 52, "Out", "", "quiet"),
    ]
    ins = [
        Box(xs[i], 40, w, 52, "Parts", f"set to {name}", "input")
        for i, name in enumerate(["Effect 1", "Effect 2", "None"])
    ]
    body = [path([(a.right, a.cy), (b.x, b.cy)]) for a, b in zip(chain, chain[1:])]
    body += [path([(i.cx, i.bottom), (c.cx, c.y)]) for i, c in zip(ins, chain)]
    body += [b.svg() for b in (*ins, *chain)]
    return Diagram(
        "effects-chain",
        "Effects wired Chain",
        "Chain: the effects in a row; a part joins at the effect it's set to, so a part on "
        "Effect 2 skips Effect 1.",
        196,
        body,
    )


def main() -> None:
    SVG_DIR.mkdir(parents=True, exist_ok=True)
    for diagram in (overview(), parts(), layers(), inside_layer(), modulation(),
                    effects_split(), effects_chain()):
        (HTML_DIR / f"{diagram.slug}.html").write_text(diagram.html())
        (SVG_DIR / f"{diagram.slug}.svg").write_text(diagram.svg())
        print(diagram.slug)


if __name__ == "__main__":
    main()
