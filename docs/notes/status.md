# Status

The one live list of what's open: to-dos, checks waiting for the keyboard
or the P-6, work in progress and parked ideas. Plans in `plans/` are
finished history; anything still open from them is here. Tick or remove an
item in the commit that settles it. Last reviewed 10 December 2026.

## After 1.2.0

1.2.0 released 11 Dec 2026 (`main` pushed, tag `v1.2.0`; its keyboard
checks were recorded in commit `071621a`; its retro is in `retros.md`).

- [ ] Optional: a latency probe. Does the GO:KEYS answer an Identity
      Request, and with what round trip? Could become a measuring helper in
      crux-midi 0.3.1.

## Mutation testing

`just mutants` (Undo, its history, what's sent), last run 11 Dec 2026
for 1.2.0: 278 changes, 57 missed, all below (10 Dec: 63). Tests added for the Undo diff, a setting back to
From sound and the keyboard effect's channel. Known not to change
behaviour: `addresses`' `|`/`^` and the first byte's shift, and
`effect_channel`'s `Unit::Keyboard` arm. The settings' format and
loading (`schema/`, `settings.rs`), first run 11 Dec 2026: 196 changes,
29 missed, all now caught by tests or gone as unused code. Left untested:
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
- [ ] **↑/↓ on a knob:** a run of presses on one knob is one Undo step, however
      long apart. Keep, or a step per pause?
- [ ] **Song presets before `main` (D-64):** their hook lines (Good Life's
      bass, Gypsy Woman's organ, Ride's sequence, Can You Feel It's bass)
      are as the sources give them. Ship them
      so, or rewrite them in the same style, and their names with them?
- [ ] **Tempo:** synced rates follow only the keyboard's tempo buttons, not the
      app's, a preset's or the P-6's (`go-keys-midi.md`). Find GO:Plus's way, or hide it?
- [ ] **What Add Part copies:** now the selected part's sound and settings,
      effect and reverb send included. The user wants to discuss it.

## To check on the GO:KEYS

One ~20 s step per message; see CLAUDE.md.

- [ ] A preset of many layer edits hung the GO:KEYS (16 Dec: House Groove,
      253 over five parts of one sound; restart needed); is it the count,
      or one sound's layers rewritten five times? At 130 (three sounds) it didn't.
- [ ] Song presets and backing tracks (D-64), the Looper on, no P-6:
      each recalled, Play, scenes one by one; what was heard and changed is
      in `plans/classic-sounds.md`. Still to hear: Good Life's stabs (A, B,
      C) and the songs' mix; Gypsy Woman and Piano House's lighter swing;
      Drum and Bass, Piano House and Downtempo backing tracks (15 Dec);
      the 33 sound drafts of 15-16 Dec (Organ Trio to Trip-Hop Groove) and the two
      "…, Red Pad" copies (Supersaw, Wobble): if kept, each replaces its own;
      Neo-Soul, Deep House, Boom Bap, Hard Bop's pickup, Organ Soul Jazz's
      comping and Afro-Cuban's clave and vibes after their fixes; the 22
      backing tracks' mix (Rock heard: "sounds good"). The red pad held
      (D-65): Organ Soul Jazz's rotary to fast, Reggae's dub throw, the
      filter down on Deep House, Techno, Trance and Synthwave. Tone (mono
      and glide basses, swelling pads), touch and voice-led chords; eight
      tracks' kit keys tuned (Bebop, Boom Bap, Funk, Synthwave …). Heard
      14 Dec 2026, "yeah all works": Fill over the band, then all back,
      and Ending stopping every part (Deep House).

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

- **Safe to change** (branch `effect-type-numbers`, worktree
  `~/Sites/go-voices-effects`; the reviews of 11 Dec 2026, D-53, D-54):
  1. ~~The settings' own format~~: done (A1–A4, A7).
  2. ~~Keyboard writes~~: done (A5, A6; D-55, invariants 16 and 31).
  3. ~~Structure~~: done (B1–B7, D-56).
  4. ~~Second line~~: clippy's catch-all lint denied where data is
     decided (checked by `just invariants`); snapshots and fixtures frozen.
  5. ~~Process~~: done (D-57): what's sent snapshotted from 1.2.0's code;
     the says-why hook and CI step; the review and spec questions.
     Claude Code refuses to skip the git hooks (a `PreToolUse` hook in
     `.claude/settings.json`, on `main`). GitHub's rule that CI pass
     before `main` was removed (12 Dec 2026, "a bit of a pain"). The checks'
     cost reviewed 12 Dec 2026 (D-57): the classics' sent snapshot gone,
     a released format's snapshot no longer frozen; each release keeps a
     file it wrote as a fixture instead.
  6. The user's own settings (backed up in
     `~/Documents/Go-Voices-backups/2026-12-11-before-format-2/`) recalled
     preset by preset on 1.2.0's code and this branch's: all 68 and the
     launch send the same bytes.
  - Next, after this merges: the nine effect types not yet offered (Bit
    crusher, Lo-fi radio, Telephone, Phonograph, Step pitch shifter, Ring
    mod, Step ring mod, Gate, Gated reverb). They come with format 3, so
    an older build opens such settings read-only, not dropping them.

- **Built-in classic presets** (`plans/classic-sounds.md`): first
  cleanup done (D-68); presets in groups (D-69). The plan, agreed
  14 Dec 2026: the songs made backing tracks where they fit (done 15 Dec:
  Amen Roller and Piano House Groove; the four after records stay demo
  songs); the Air presets made into good work, gently ("i like the
  vibe"): the best sounds kept and polished (to hear with the user), a
  split to play and a downtempo backing track (drafted 15 Dec, then made
  more Air: Moon Safari Split, Backing: Downtempo; All I Need Split
  out, 15 Dec), none removed unheard; then the gaps; names in a final
  cleanup (no "Backing:" or "Song", each song with its tempo). To work on:
  Rip Groove C. Never heard: the released genre sounds (House Organ Bass
  to Warbly Tape Pad, ~25), All I Need's Strings, Moog, Guitar, Layer, Hide Lead. Everything new is a draft (D-67):
  only marked published, at the user's word, does it ship. Before
  merging: D-69's "factory" mark is in format 2, so main's build (not
  1.2.0: format 1) saves it away: on 15 Dec it turned every app preset
  into Yours (put back by name, 16 Dec). Gone once this merges.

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
- Master EQ (no address in the map); different bend up and down ("niche").
- The Looper's live effects (Repeat, Drop, Filter); the P-6's pads, CTRL knobs.
- Seamless switching (Patch Remain instead); One Sound, One/Split/Layer (Add Part).
- A drum-kit preset marked on its lane.
