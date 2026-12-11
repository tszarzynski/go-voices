---
name: device-check
description: Run a check on the GO:KEYS or the P-6 with the user, one short step at a time, and record the result in docs/notes/status.md. Use for anything listed under "To check on the GO:KEYS" or "To check with a P-6", or any by-ear test.
---

# A check on the keyboard, with the user

The user plays and listens; the agent does everything else.

1. Pick the check from `docs/notes/status.md`. Prepare the app first: build
   and `just apple run` if code changed; quit, reopen and set up state
   yourself (`tools/ui/`, see `/ui-shot`). Never make "quit the app" or
   "relaunch" a step for the user.
2. Anything you can check without ears, check yourself: read the keyboard's
   memory over MIDI (RQ1, as `tools/probes/` do; read only, never write
   outside invariant 16's list) and screenshots.
3. Give **one step per message**, about 20 seconds: which exact control,
   what to play, what to listen for, and the answer wanted (yes/no, or
   none / a little / strong). Don't say which setting is on when the ear
   could be led. **Wait for "go"** before starting anything timed.
   **Before writing the steps, trace the sound path** from the key played
   to what's heard, with `docs/guide/how-sound-is-made.md` (its "No
   sound?" list): every switch, depth, level and layer it passes through
   must be set in the steps (an LFO on Step does nothing without a depth;
   a layer only sounds at its keys and velocities).
   Looper steps that work: ● only arms a track; recording needs the clock
   playing (Space), then a click on an empty slot of the armed track,
   played into, and a second click on it to end at the next bar.
4. Driving the app during a check: Stage Manager moves the app's windows
   aside when the user works elsewhere, and clicks then miss. Run `open`
   on the app before each step and check `target/ui-tools/wins`; keys sent
   with `type` don't reach it reliably, so press menu items and buttons
   through `ax` instead. Mind windows overlapping what you click.
5. Afterwards, leave the setup as it is unless the user asks for it put
   back (they said so, 11 Dec 2026).
6. Record the result in `status.md` in the same commit: tick the item, with
   the date and the user's words (e.g. "heard, 10 Dec 2026: 'works'"). A
   failure becomes a to-do with what was heard.
