# Status

The one live list of what's open: to-dos, checks waiting for the keyboard
or the P-6, work in progress and parked ideas. Plans in `plans/` are
finished history; anything still open from them is here. Tick or remove an
item in the commit that settles it. Last reviewed 14 December 2026.

## After 1.2.0

1.2.0 released 11 Dec 2026 (`main` pushed, tag `v1.2.0`; its keyboard
checks were recorded in commit `071621a`; its retro is in `retros.md`).

- [ ] Optional: a latency probe. Does the GO:KEYS answer an Identity
      Request, and with what round trip? Could become a measuring helper in
      crux-midi 0.3.1.
- [ ] The main window reads the whole view model, redrawing on every
      render (D-63): give its views only their pieces, as the others have.

## Mutation testing

`just mutants` (Undo, its history, what's sent), last run 11 Dec 2026
for 1.2.0: 278 changes, 57 missed, all below (10 Dec: 63). Tests added for the Undo diff, a setting back to
From sound and the keyboard effect's channel. Known not to change
behaviour: `addresses`' `|`/`^` and the first byte's shift, and
`effect_channel`'s `Unit::Keyboard` arm. The settings' format and
loading (`schema/`, `settings.rs`), first run 11 Dec 2026: 196 changes,
29 missed, all now caught by tests or gone as unused code. Undo's step
names and `History::settle` (14 Dec 2026): every event is named in full,
no catch-all, so a name dropped doesn't build; the guarded names, a
settle and restore's preset loaded each have a test, or the code went.
Run again over `undo.rs` and `history.rs`: 138 changes, only the four
known in `addresses` missed. The effect types' rewrite and the nine
added (D-59), over the lines they changed (`--in-diff` 5e6b986..main,
14 Dec 2026): 85 changes, 65 caught, 20 that don't build, none missed.
The rest of the core that writes the sound (15 Dec 2026, branch
`mutation-gaps`): 2,552 changes, 347 missed. Group 1, where bytes go
(about 70): done. Each kit, layer, part, effect and keyboard setting,
and the wave's bytes, are checked against Roland's own MIDI Implementation table
(`tools/roland-tables.py`, its fixture), through the tooltips' Roland
names; every sound and kit byte found where it's written; route numbers
past the last refused; Reset keys and "follows" set by value written.
The random runs take the Layers tab's own events too. Known not to
change behaviour: `|`/`^` where bits don't overlap (`decode`, `linear`,
`wave`, `stop_all`). The fake shell now checks, after every step of
every test once nothing waits to be sent, that each Layers and Kit tab
setting shown is what the simulated keyboard holds (its answers taken
as the sound's own, the app's writes kept); the random runs every 10th
change. Group 2, the words shown: one snapshot of every setting's name,
tooltip, choices and value text (`words_shown.rs`), each range sampled
where its words change: 216 word changes, all caught but four that can't
change a word (`pan`'s and `pan_offset`'s `<`, the centre matched first;
a layer rate's `v > 127`, which falls back to the number either way).
Group 3, the logic (branch `mutation-logic`): 134 of 804 missed, then
tests for dimming, Compare, parts, layers, keys, presets, more like this,
the kit's reads, older saved settings and the red pad; a key pasted outside
the kit refused; only the user ends a Compare (D-62). The 38 left can't
change anything (bits apart, `editing()`'s clamp, the Undo guard, reads).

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


- [x] The nine new effect types (D-59), heard 14 Dec 2026, one step each
      on Effect 1, all "y": each sounds as named and its settings move it;
      Bit crusher's Level at 0 silences it (slot 3, as the guide); Gated
      reverb's gate time from barely there to about half a second; the
      step pitch shifter's bars all at the top an octave up. Gate:
      "cannot judge. all sounds muffled if i turn threshold right", its
      Mode (Gate/Duck) clearly heard. Starting values not asked about.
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

- **`main` not pushed** (14 Dec 2026): 51 commits ahead of GitHub, Safe
  to change, the Looper's disarm (D-58), Undo's names and the nine new
  effect types (D-59, merged 14 Dec, heard) among them;
  pushed at the user's word. `just` and `just check-nostd` pass on it.
  The user's own settings (live, 99 presets, and the 11 Dec backup) send,
  show and keep the same on it as before the effect rewrite (8edfe10).
- **Safe to change** (D-53 to D-57): merged into `main` 12 Dec 2026. The user's own settings (backed up in
  `~/Documents/Go-Voices-backups/2026-12-11-before-format-2/`) send the
  same bytes on 1.2.0's code and this. Left:
  - The `presets` branch writes `classics.json` in format 1: convert its
    presets to format 2 when it's merged (`schema::v1::into_v2`).

- **Built-in classic presets** (`plans/classic-sounds.md`): branch
  `presets`, worktree `~/Sites/go-voices-presets`, 12 commits not merged
  (Inner City's Big Fun and Good Life, as heard). Each preset is heard and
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
