"""MkDocs hooks for the documentation site (see mkdocs.yml).

Shortcuts written in the pages as plain text (⌘L, ⌥⌘1, ↑) are drawn as key
caps, and sound addresses (87·72·059) as readouts, so the Markdown stays
plain. Only text between tags is touched, never code, links' targets or
attributes.
"""

import re

SKIP = re.compile(r"(<pre.*?</pre>|<code.*?</code>|<[^>]+>)", re.S)
SHORTCUT = re.compile(r"(?<![\w>])([⌃⌥⇧⌘]+(?:[A-Z0-9?=+−←→↑↓]|F\d+))(?!\w)|(?<![\w→])([↑↓])(?![\w])")
ADDRESS = re.compile(r"(?<![\w·])(\d{2,3}·\d{1,3}(?:·\d{3}(?:–\d{3})?)?)(?![\w·])")


def _text(text: str) -> str:
    text = SHORTCUT.sub(lambda m: f"<kbd>{m.group(1) or m.group(2)}</kbd>", text)
    return ADDRESS.sub(r'<span class="gv-readout">\1</span>', text)


def on_page_content(html, page, config, files):  # noqa: ARG001 (MkDocs' signature)
    return "".join(part if SKIP.fullmatch(part) else _text(part) for part in SKIP.split(html))
