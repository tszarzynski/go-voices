# Looper

!!! note "Not published yet"
    The Looper is experimental, switched on in About. This page is kept out of the site (`exclude_docs` in `mkdocs.yml`) until it's released. Then:

    - take it out of `exclude_docs`; move `notes/p6-midi.md`, `notes/looper-backlog.md` and `notes/visual-review.md` back to `docs/` (fixing the paths that name them), and add this page and the first two to the nav;
    - put the lines below back where they came from;
    - revert the Looper's lines in `design-system.md` and `go-keys-midi.md` as commit `b2607d1` reworded them (`git show b2607d1`).

Records what you play into clips: one track for each part, so track [2] plays part [2]. Switch it on in About (Experimental), then open it from the Window menu (⌘⇧L).

## From the Arrangement page

- **MIDI only:** while a track is armed in the Looper, the keys play only its part, MIDI-only or not, so you hear and record it on its own; disarm it and every part plays as its plug says.
- **Remove:** a part's Looper track and loops go with it, and the parts after it take their tracks down with them.

## Timing with the P-6

The Devices sheet's P-6 card shows whether the P-6 is connected, and sets its timing with the GO:KEYS over Bluetooth: how early loops play, and how much earlier notes from the keys record. Set each once by ear.

## Undo

[Undo](presets.md#undo) (⌘Z) takes back changes to clips (a recording, a capture, an overdub pass, quantise, double, rename, delete) and to tracks (mute, source, length). A clip put back while it plays keeps playing in time, and the other clips aren't touched. Undo leaves alone what the Looper is playing, and isn't available while a track is recording, counting in or overdubbing.

## Shortcut

| Keys | Does |
|---|---|
| ⌘⇧L | Open the Looper |
