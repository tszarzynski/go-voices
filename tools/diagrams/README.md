# Diagrams for the docs

The docs' diagrams (`docs/guide/how-sound-is-made.md`,
`docs/guide/architecture.md` and `docs/go-keys-midi.md`), drawn by
`build.py` with the diagram-design plugin's rules (Claude Code). Change a
diagram in `build.py`, then `python3 tools/diagrams/build.py`: it writes
`docs/assets/diagrams/<name>.svg`, which the page includes inline (so it
uses the site's own fonts), and `<name>.html` here for the plugin's checks
(`self_check.py`, `verify_geometry.py`) and previews. The previews link the
docs' fonts, which `self_check.py` flags; that's expected.

`style-guide.md` is this repo's skin for the plugin: the docs' colours and
type (D-42). The plugin doesn't find it by itself (it looks in the home
folder or a marker at the repo root): when drawing, use this file as the
effective style guide in place of the plugin's own.
