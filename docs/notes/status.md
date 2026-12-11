# Status

The one live list of what's open: to-dos, checks waiting for the keyboard
or the P-6, work in progress and parked ideas. Plans in `plans/` are
finished history; anything still open from them is here. Tick or remove an
item in the commit that settles it. Last reviewed 10 December 2026.

## Next release

`main` holds the Looper (behind its switch) and Undo, merged locally and
**not pushed**: the user wants the release complete before it goes out
(pushing also redeploys the docs site). In order:

- [x] The release's keyboard checks, heard 11 Dec 2026 (route from the
      silver pad to Level −15 on JUNO-106 Str; the Looper on its own clock):
      the Layers Editor's follow row, On "louder on the left", Reverse
      "quieter", Off "same"; the click stops when Space stops the clock
      ("yes"); a part removed while a later track's loop plays, the loop
      moving down with its part, "kept playing same sound".
- [ ] Optional: a latency probe. Does the GO:KEYS answer an Identity
      Request, and with what round trip? Could become a measuring helper in
      crux-midi 0.3.1.
- [ ] `/release` at the user's word: `CHANGELOG.md`'s Unreleased becomes
      `docs/releases/v1.2.0.md` (or the number the user picks), checks,
      push and tag. The first CI run after the dependency opt-level change
      rebuilds dependencies (a few minutes longer).
- [ ] The first retro (CLAUDE.md, `retros.md`): five minutes, the four measures; and
      review the "Who decides what" table, in use since 10 Dec 2026.

## Mutation testing

`just mutants` (Undo, its history, what's sent), last run 11 Dec 2026
for 1.2.0: 278 changes, 57 missed, all below (10 Dec: 63). Tests added for the Undo diff, a setting back to
From sound and the keyboard effect's channel. Known not to change
behaviour: `addresses`' `|`/`^` and the first byte's shift, and
`effect_channel`'s `Unit::Keyboard` arm. Left untested:
- [ ] The step names in `undo::cause`/`loop_cause`/`take_name`: a removed
      name shows "Undo Change". Wording only; a table test would copy the
      match.
- [ ] `History::settle` and `restore`'s filter of the loaded preset: no
      case found where what's kept differs after a step is put back.

## To decide with the user

- [ ] **Part 8:** the app takes it off the keys but leaves its level alone,
      for Loop Mix. Should it be silenced too when the app doesn't play it?
      Check first whether Loop Mix sets part 8's level itself when it
      starts (it rewrites its parts' sounds).
- [ ] **What Add Part copies:** now the selected part's sound and settings,
      effect and reverb send included. The user wants to discuss it.

## To build

- [ ] **Undo: a knob turn ends where the drag ends.** Two separate turns of
      the same knob are two steps (now merged). The shell tells the core
      when a drag ends; the core merges only within one drag.

## To check on the GO:KEYS

One ~20 s step per message; see CLAUDE.md.

- [ ] With the keyboard's Octave at −3, does the lowest key (note 0) play a
      MIDI-only part, whose zone is parked on note 0? If so, park it
      elsewhere.
- [ ] The Part tab's Tune group: coarse and fine on a layer, bend range,
      temperaments. (`plans/go-voices.md` #tune-hardware)
- [ ] A pasted layer sounds like the one copied. (#layer-copy-hardware)
- [ ] A layer limited to some keys or velocities plays only there.
      (#layer-ranges-hardware)

## To check with a P-6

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

- **Built-in classic presets** (`plans/classic-sounds.md`): branch
  `presets`, worktree `~/Sites/go-voices-presets`, 12 commits not merged
  (Inner City's Big Fun and Good Life, as heard). Each preset is heard and
  tuned with the user before it's kept. Kept off releases until the user
  says (0.9.0 and 1.0 went out without it).

## The Looper (behind its switch)

What's left before it's released; history in `looper-backlog.md`.

- [ ] Publish it, at the user's word: the steps are at the top of
      `docs/guide/looper.md`.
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

## Not doing

Decided against; see `decisions.md` for why.

- The app playing notes itself: Local Off, an arpeggiator, a stepped glide.
- Master EQ (no address in the map).
- Different bend up and down ("sounds niche").
- The Looper's live effects (Repeat, Drop, Filter); the P-6's pads and CTRL
  knobs.
- Seamless switching (replaced by Patch Remain); Back to One Sound and the
  One/Split/Layer starts (replaced by Add Part).
- A drum-kit preset marked on its lane.
