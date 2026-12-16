# The looper: backlog

> **History.** How the Looper was built, item by item. What's still open for it is in [status.md](status.md), "The Looper".

What's left for the P-6 looper (branch `p6-looper`), kept simple and enjoyable to play. The Android app is planned separately. Agreed 8 December 2026; the order is still to be decided.

## Playing

1. **Overdub** (built 8 December 2026, to try): O, a track's Overdub (+) button or right-click → *Overdub* starts it at once on the playing clip; the P-6's notes are heard live and added on top, pass after pass, its length kept. Stopping, recording again or the P-6 stopping ends it. Right-click → *Record again* replaces the clip instead. Overdub takes everything on the granular channel, so the P-6's own pattern, if it plays, is added again each pass: overdub with an empty or stopped pattern. (The P-6's pattern and Keyboard mode send alike, so they can't be told apart; skipping notes the loop already had was tried and taken out.)
2. **Keyboard keys** (built 8 December 2026, to try): 1–8 launch scenes; ↑ ↓ select a part; ← → move a clip cursor on it (drawn lighter), Return launches that clip (records into it if empty), ⌫ clears it; R record, S stop the part, ⇧S Stop All, M mute, G granular, Space play or stop (no P-6), Esc deselect. O overdub, D double, F play once, Q quantise, K record from the keys.
3. **Launch quantise** (built 8 December 2026): "Launch ½ 1 2 bar" in the header; kept with the song.
4. **Record from the GO:KEYS** (built 8 December 2026, to try): right-click a part → Records → its part on the GO:KEYS, or K; the lane says "From GO:KEYS" under its name. The input delay is in Devices, in the P-6 card. A source for each track, P-6 or GO:KEYS, kept with the song. The GO:KEYS sends what's played on each part's channel, so a track records its own part. Notes arrive late over Bluetooth, so an input delay (about 10 ms to start, by ear) moves them back onto the beat.
5. **One-shot clips (fills)** (built 8 December 2026, to try): F, or right-click → *Play Once*; the slot shows ①. A clip set to play once plays to its end, then its part goes back to the clip it was playing (or stops, if none). Launching or stopping anything else on the part cancels going back; recording into a one-shot makes it a loop again. Kept with the song. A one-shot can also stop its part instead (*Then Stop*, under *Play Once*; the slot shows a squared 1; D-66, 14 December 2026). A scene whose clips are all one-shots that go back leaves the tracks without one playing (a fill scene); any other scene stops them.
10. **Quantise a clip** (built 8 December 2026, to try): Q, or right-click → *Quantise*, snaps its notes to the nearest 1/16, keeping each note's length; Q or *Undo Quantise* puts them back, until the clip changes (the notes as played aren't kept with the song). Maybe later: quantise as it records.
11. **Double a clip** (built 8 December 2026, to try): D, or right-click → *Double*, makes a 1-bar clip 2 bars (2 → 4, 4 → 8) with its notes twice, so the second half can be overdubbed or changed: a loop that varies.
13. **Play scenes in order** (idea, liked 14 December 2026): each scene a number of bars, the Looper moving on to the next by itself, or one scene repeated while it's practised. For playing practice.
14. **MIDI import and export** (idea, parked 14 December 2026): a clip or scene saved as a `.mid`; a file opened into slots, a long one split into 8-bar clips across scenes, to practise along with.
9. **Send a clip to the P-6's pattern** (idea): if the P-6's real-time recording takes notes over MIDI, the app could play a clip into it. A probe would tell.

12. **Without a P-6** (built 9 December 2026, to try): the Looper runs its own clock at the keyboard's Tempo (set in Devices). The header says GO:KEYS, with Play / Stop (or Space) instead of Granular; every track records its part on the GO:KEYS, and the Source menu hides. A P-6 connecting stops the app's clock and leads, and tracks go back to their own sources. The GO:KEYS sends Start and Stop with Loop Mix but no clock (probe `tools/probes/gokeys_clock.py`); its Start and Stop are ignored. While a track is armed for the keys, they play only its part (MIDI-only or not; MIDI still plays every part); MIDI-only settings aren't changed, and each part plays as set again when it's disarmed. The header, without a P-6: Play / Stop, the tempo (− / +, the keyboard's own, as Devices sets it), Click (a tick on the Mac each beat while playing, louder on a bar's first, asked 100 ms ahead on the host clock; kept) and the beat dots, resting while stopped. Later: the first loop setting the tempo.

## Keeping and setting up

6. **Songs** (built 8 December 2026): a preset keeps the looper's clips, scene names (right-click a scene → Rename…) and launch quantise with the parts' sounds; recalling it asks about unsaved changes as for any preset. The session is kept between launches, saved when a recording or overdub ends, a clip is cleared, or a track's length, mute or source changes.
7. **Choose each part's sound in the Looper window,** from the catalogue, as the main window does.

## To check with a P-6

Moved to [status.md](status.md), with everything else still open.

## Audio (later)

8. **Recording, an EQ display, and a master EQ and compressor,** from the P-6's USB audio, which carries everything (the GO:KEYS goes into the P-6's mix in). Use existing libraries for recording and processing.

## Housekeeping (ask first)

- ~~Tag and push crux-midi 0.3.0, and point go-voices at the tag.~~ Done 10 December 2026.
- ~~Merge `p6-looper` into main; document the Looper window.~~ Merged 10 December 2026; its user guide page is `docs/guide/looper.md`, kept off the site until the Looper is released.

## Settled

- **Arm separate from select; clip names** (8 December 2026): each part has an Arm button (A; ⌘-click or ⇧A adds). Arming one disarms the others of the same source (P-6 or GO:KEYS), so a P-6 part and a keys part can be armed together. The P-6 plays its armed parts live; an empty slot records on an armed part and stops an unarmed one; Record arms its part. Selecting is the window's own: the larger lane, the cursor, what the keys act on. Arming means hearing (as Ableton's Monitor Auto): the looper's own MIDI only / Monitor off is gone. Clips take names (right-click → Rename…, or N), shown in the slot, gone when it's cleared or recorded over; no colours.

- **Capture and ending late** (8 December 2026): C or the Capture button makes a clip of the phrase just played (from its bar line, after a bar of silence, to the nearest bar line, up to 8 bars), playing at once in time. Record pressed within a beat after a bar line ends the recording at that line. Next: arming separate from selecting; clip names (no colours). Undo is separate. The count-in rule differs from Ableton (which always starts at the next launch point): the user is testing it.

- **A loop's length is how long you record** (8 December 2026): Record starts it at the next bar, Record again ends it at the next bar line and plays it, Stop ends it and stops; 1–8 bars, ending by itself at 8. A part can instead be set to 1, 2, 4 or 8 bars (right-click → Length), recording that long and then playing. Record pressed under half a launch point before one counts in to the one after.

- **Tempo:** while the P-6 is connected the keyboard's Tempo is the P-6's, held to whole beats a minute (it moves once the P-6's is 0.8 away), sent at a bar's start, not kept in presets.
- **Live effects** (Repeat, Drop, Filter) dropped, 8 December 2026: the GO:KEYS goes through the P-6's mix in, so its filter and effects already do this, and the rest felt gimmicky.
- **P-6 Keyboard mode** records already: its pads send notes on the granular channel. A drum kit on a part, played from Keyboard mode, is the drum machine.
- **The P-6's pads** aren't used: they always sound (unless turned to level 0 on the P-6, which still sends notes), and the looper can't silence them.
- **The P-6's CTRL knobs** send nothing in playing mode.
