# Looper

The Looper records what you play into clips. There's one track for each part, so track [2] plays part [2]. Open it with **Looper** at the top of the main window, or from the Window menu (⌘⇧L). A preset with loops has a loop icon in the list, and picking one opens the Looper.

To hear it straight away, open **Backing Tracks** in the sidebar's Presets section, pick one and launch a scene.

## Keeping time

The Looper plays at the keyboard's tempo.

- **Play** (or Space) starts and stops it.
- **−** and **+** set the tempo, the same one as in [Devices](settings.md#the-devices-sheet).
- **Click** ticks each beat on the Mac, louder on the first of a bar.

You can also start and stop it [from an external MIDI device](#external-midi-device).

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

## Timing over Bluetooth

Notes take a moment to travel between the Mac and the keyboard. Two settings in the [Devices sheet](settings.md#the-devices-sheet) make up for it. Set each once by ear:

- **Loops play early:** raise it if loops lag the click (or the P-6), and lower it if they rush.
- **Keys record earlier:** raise it if what you record from the keys plays back late, and lower it if it's early.

## External MIDI device

A MIDI device on USB can control the Looper. It's been tested with the Roland P-6, the only device it works with so far.

To use it, open About, switch on **External MIDI device** under Experimental, and connect the P-6 with a USB cable.

- **Playback:** the P-6 starts and stops the Looper, and sets its tempo. The Looper's header says "Playback controlled by P-6" in place of Play, and the keyboard's tempo follows too.
- **Patterns:** the notes of the P-6's pattern (its granular track, on MIDI channel 4) play the armed track's part on the GO:KEYS, and you can record them into clips. Each track records either the P-6 or the keys: choose which under Source, in the track's menu.
- **Granular**, in the header, switches the P-6's own granular sound on or off. Arming a track for the P-6 switches it off, so you hear only the GO:KEYS.

Scenes and clips are still launched in the Looper's window.

While it's switched on, the Devices sheet has a P-6 card that shows whether the P-6 is connected.

What the P-6 sends and takes over MIDI is in [The P-6 over USB MIDI](../p6-midi.md).

## Undo

[Undo](presets.md#undo) (⌘Z) takes back changes to clips (a recording, a capture, an overdub pass, quantise, double, rename, delete) and to tracks (mute, source, length). A clip put back while it plays keeps playing in time, and the other clips aren't touched. Undo leaves alone what the Looper is playing, and isn't available while a track is recording, counting in or overdubbing.

## Shortcuts

| Keys | Does |
|---|---|
| ⌘⇧L | Open the Looper |
| Space | Start or stop it, unless an external device controls it |
| 1–8 | Launch a scene |
| ⌘-click | Arm more than one track |
