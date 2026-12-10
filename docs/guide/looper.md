# Looper

!!! note "Not published yet"
    The Looper is experimental, switched on in About. This page is kept out of the site (`exclude_docs` in `mkdocs.yml`) until it's released. Then:

    - take it, `p6-midi.md`, `looper-backlog.md` and `visual-review.md` out of `exclude_docs`, and add the first three to the nav;
    - put the lines below back where they came from;
    - revert the Looper's lines in `design-system.md` and `go-keys-midi.md` as commit `b2607d1` reworded them (`git show b2607d1`).

Records what you play into clips: one track for each part, so track [2] plays part [2]. Switch it on in About (Experimental), then open it from the Window menu (⌘⇧L).

## From the Arrangement page

- **MIDI only:** while a track is armed in the Looper, the keys play only its part, MIDI-only or not, so you hear and record it on its own; disarm it and every part plays as its plug says.
- **Remove:** a part's Looper track and loops go with it, and the parts after it take their tracks down with them.

## Shortcut

| Keys | Does |
|---|---|
| ⌘⇧L | Open the Looper |
