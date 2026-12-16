# Status

The one live list of what's open: to-dos, checks waiting for the keyboard
or the P-6, work in progress and parked ideas. Plans in `plans/` are
finished history; anything still open from them is here. Tick or remove an
item in the commit that settles it. Last reviewed 16 December 2026.

## After 1.2.0

1.2.0 released 11 Dec 2026 (`main` pushed, tag `v1.2.0`; its keyboard
checks were recorded in commit `071621a`; its retro is in `retros.md`).

- [ ] Optional: a latency probe. Does the GO:KEYS answer an Identity
      Request, and with what round trip? Could become a measuring helper in
      crux-midi 0.3.1.
- [ ] The main window reads the whole view model, redrawing on every
      render (D-63): give its views only their pieces, as the others have.

## Mutation testing

- [ ] What a release runs again: `just mutants` covers Undo, its history,
      what's sent and the settings' format; groups 1–3 covered the rest of
      the core once (15 Dec, `plans/mutation-testing.md`, with the changes
      known not to change behaviour). Rerun them, or only `--in-diff`?

## To decide with the user

- [ ] **Part 8:** the app takes it off the keys but leaves its level alone,
      for Loop Mix. Should it be silenced too when the app doesn't play it?
      Check first whether Loop Mix sets part 8's level itself when it
      starts (it rewrites its parts' sounds).
- [ ] **↑/↓ on a knob:** a run of presses on one knob is one Undo step,
      however long apart. Keep, or a step per pause (time window)?
- [ ] **What Add Part copies:** now the selected part's sound and settings,
      effect and reverb send included. The user wants to discuss it.

## To check on the GO:KEYS

One ~20 s step per message; see CLAUDE.md.

- [ ] Compare held while the Looper's own clock plays (no P-6): still the
      sound as made until let go (D-62)?
- [ ] A drum kit picked on part 2 (two or more parts), and a kit on part 1
      after a reconnect or a preset recalled: does it play the kit? The app
      sends those as a DT1 to the part's patch (`10 00 2n 04`) alone, and
      `plans/drums.md` says that write loads the kit's data while the part
      plays its old sound. If so, kits need bank select + PC there.
- [ ] How the sound is made, "No sound?" (D-51): a chorus send with every
      layer sending none; a layer played outside its velocities; an LFO
      at depth 0. Each silent or unchanged as the page says? Also the
      page's names checked against the running app.

- [ ] Undo, one step per drag (D-26, merged 11 Dec): a part's keys band
      and a layer's velocity range, each dragged twice, are two steps (the
      knob, key range and step bars were tried).


- [ ] With the keyboard's Octave at −3, does the lowest key (note 0) play a
      MIDI-only part, whose zone is parked on note 0? If so, park it
      elsewhere.
- [ ] The Part tab's Tune group: coarse and fine on a layer, bend range,
      temperaments. (`plans/go-voices.md` #tune-hardware)
- [ ] A pasted layer sounds like the one copied. (#layer-copy-hardware)
- [ ] A layer limited to some keys or velocities plays only there.
      (#layer-ranges-hardware)

## To check with a P-6

- [ ] A track armed, then another preset recalled, then Play on the P-6
      with a pattern in it: no track is lit, and the keyboard plays
      nothing of the pattern (D-58).

The Looper's Undo (checked in the tests, and on the GO:KEYS without a P-6):

- [ ] A clip edited while it plays (double, quantise or delete), then ⌘Z:
      it plays on in time with its notes as before; another playing track
      doesn't skip.
- [ ] A recording from the P-6, then ⌘Z: the slot is empty again, its held
      notes let go.
- [ ] An overdub pass, stopped, then ⌘Z: the clip's notes as before the
      pass, one step called *Undo Overdub*.
- [ ] While a track counts in, records or overdubs, Edit ▸ Undo is greyed
      out.
- [ ] A playing track muted, then ⌘Z: it plays again on the beat.

## In progress

- **Help on the web (D-74):** branch `help-on-web`, not merged. The Help
  window is gone; ⌘? opens the guide, the Looper's unlisted page while it's
  on; the guide has everything Help said. Waits on the user's look and a
  review, then the site's deploy with the next push (until then ⌘?'s
  Looper link and the new guide text aren't live).

- **`main` not pushed** (16 Dec 2026): 73 commits ahead of GitHub: Safe
  to change, the Looper's disarm (D-58), Undo's names, the nine new
  effect types (D-59, heard), mutation testing's tests, the editor checked
  against the keyboard (D-60), values worded alike (D-61), Compare (D-62),
  the shell's redraws (D-63), the menu bar (D-70) and narrow part lanes, the star in the list only (D-73); pushed at the user's
  word. `just` and `just check-nostd` pass on it. The user's own settings (live, 99
  presets, and the 11 Dec backup) sent, shown and kept the same as before
  the effect rewrite, checked at 8edfe10 (14 Dec).
- **Built-in classic presets** (`plans/classic-sounds.md`): branch
  `presets`, worktree `~/Sites/go-voices-presets`, 65 commits not merged
  (Inner City's Big Fun and Good Life, as heard). Its decisions are
  renumbered D-64 to D-69 and its invariant 34 on `presets-renumber`
  (16 Dec), as `main` had taken D-58 to D-63 and 32: fast-forward
  `presets` to it before anything else there. Each preset is heard and
  tuned with the user before it's kept. Kept off releases until the user
  says (0.9.0 and 1.0 went out without it).

## The Looper (behind its switch)

What's left before it's released; history in `looper-backlog.md`.

- [ ] Publish it, at the user's word: the steps are at the top of
      `docs/guide/looper.md`.
- [ ] **Hear the P-6 on this Mac** (asked 14 Dec 2026; spec first): a
      switch and a volume in the P-6's card in Devices plays its USB audio
      (the GO:KEYS through its mix in) out of the Mac, so no Ableton or
      QuickTime is needed. Picks the P-6 by name, never the microphone;
      kept; behind the Experimental switch; AVAudioEngine, as the click.
      Expect 5–10 ms of delay; the P-6's headphone socket has none.
- [ ] **Play scenes in order** (liked 14 Dec 2026; `looper-backlog.md`
      13): for playing practice.
- Later: recording, an EQ display and a master EQ and compressor from the
  P-6's USB audio (use existing libraries, not hand-written DSP); sending a
  clip to the P-6's pattern (needs a probe).

## Parked (each needs the user's word to start)

- **Mobile performance app:** Android first (the user's phone), iOS later.
  Browse and arrange sounds, light effects, the Looper; no layer or kit
  editing. One core: the looper already lives in the shared Rust core. Mac
  first for hardware checks. Choosing each part's sound from the Looper's
  own screen belongs here, not on the Mac, and needs UX research first
  (10 Dec 2026). Android shell pattern: `~/Sites/chord-detector`
  (BoltFFI `[targets.android]`, Kotlin, Compose, `MidiShell.kt`,
  `BleScanner.kt`).
- **iPhone and iPad** (`plans/go-voices.md`, "iOS parked", says how to bring
  them back).
- **Super Layer:** one sound on several layered parts, fine tune spread
  round zero, pan spread. The keyboard has none of its own (probed), so it
  would be built from parts; check it against the app's scope with the user.
  Warn about voices (copies × layers per key).
- **A mute for each effect,** off without losing its settings.
- **Saving sounds and kits to the keyboard's user slots:** overwrites stored
  data; needs a backup and a check first.
- **Not exposed yet:** the layers' release velocity, wave tempo sync.
- **Outside controllers** (CC 2, CC 4, CC 11) for effect controls and
  routes: needs the app to route another controller's messages first.
- **A part's receive switches,** Hold above all (the pedal sustaining one
  part); probe first.
- **Quieter scroll bars** (`visual-review.md`, "Open: quieter scroll
  bars").

## Not doing (decided against; `decisions.md` says why)

- The app playing notes itself: Local Off, an arpeggiator, a stepped glide.
- Master EQ (no address in the map).
- Different bend up and down ("sounds niche").
- The Looper's live effects (Repeat, Drop, Filter); the P-6's pads and CTRL
  knobs.
- Seamless switching (replaced by Patch Remain); Back to One Sound and the
  One/Split/Layer starts (replaced by Add Part).
- A drum-kit preset marked on its lane.
