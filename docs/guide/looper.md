---
search:
  exclude: true
---

# Looper

<!--
Experimental, switched on in About (D-43). This page is published but
unlisted: `not_in_nav` in `mkdocs.yml`, out of search by the front matter
above, and linked only from the app's Help menu while the Looper is on.
When the Looper is released:

- take it out of `not_in_nav` and drop the front matter; move
  `notes/p6-midi.md`, `notes/looper-backlog.md` and `notes/visual-review.md`
  back to `docs/` (fixing the paths that name them), and add this page and
  the first two to the nav;
- put the lines under "Tracks and parts" back in `arrangement.md`, and the
  shortcuts in `shortcuts.md`;
- revert the Looper's lines in `design-system.md` and `go-keys-midi.md` as
  commit `b2607d1` reworded them (`git show b2607d1`).
-->

!!! note "Experimental"
    The Looper is still being tried: it may change, or go. Switch it on in About (Experimental).

The Looper records what you play into clips. There's one track for each part, so track [2] plays part [2]. Open it from the Window menu (⌘⇧L).

## Keeping time

- **Without a P-6** the Looper keeps its own time, at the keyboard's tempo. Play (or Space) starts and stops it. − and + set the tempo, which is the keyboard's own, the same one as in Devices. Click ticks each beat on the Mac, louder on the first of a bar.
- **With a P-6** on USB, the P-6's clock leads: start and stop it there. Each track records either the P-6 or the keys (Source, in the track's menu), and Granular switches the P-6's own granular sound.

## Recording

- **Arm** a track to play and record its part. While a track is armed, the keys play that part alone, even a MIDI-only one. Disarm it and every part plays as set. ⌘-click arms more than one track.
- **Record** starts a clip at the next bar, in the slot under the cursor. Press Record again to end it at a bar line.
- **Capture** makes a clip of what you just played, without pressing Record.
- **Overdub** plays over a loop and adds to it.

## Playing

- **Scenes** launch a column of clips at once (or press 1–8). **Launch** sets when clips start: on the next half bar, bar or two bars.
- Right-click a clip to double, quantise or rename it, or to play it once, as a fill.
- **Mute** silences a track while its clips keep running in time. A part muted in the arrangement silences its track too.

## Tracks and parts

- **MIDI only:** while a track is armed in the Looper, the keys play only its part, MIDI-only or not, so you hear and record it on its own; disarm it and every part plays as its plug says.
- **Remove:** a part's Looper track and loops go with it, and the parts after it take their tracks down with them.

## Timing with the P-6

The Devices sheet's P-6 card shows whether the P-6 is connected, and sets its timing (on USB) against the GO:KEYS (on Bluetooth): how early loops play, and how much earlier notes from the keys record. Set each once by ear.

## Undo

[Undo](presets.md#undo) (⌘Z) takes back changes to clips (a recording, a capture, an overdub pass, quantise, double, rename, delete) and to tracks (mute, source, length). A clip put back while it plays keeps playing in time, and the other clips aren't touched. Undo leaves alone what the Looper is playing, and isn't available while a track is recording, counting in or overdubbing.

## Shortcuts

| Keys | Does |
|---|---|
| ⌘⇧L | Open the Looper |
| Space | Start or stop it (without a P-6) |
| 1–8 | Launch a scene |
| ⌘-click | Arm more than one track |
