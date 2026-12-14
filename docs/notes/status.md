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
- [ ] **↑/↓ on a knob:** a run of presses on one knob is one Undo step,
      however long apart. Keep, or a step per pause (time window)?
- [ ] **Song presets before `main` (D-58):** their hook lines (Good Life's
      bass, Gypsy Woman's organ, Ride's sequence, Can You Feel It's bass)
      are as the sources give them. Ship them
      so, or rewrite them in the same style, and their names with them?
- [ ] **What Add Part copies:** now the selected part's sound and settings,
      effect and reverb send included. The user wants to discuss it.

## To check on the GO:KEYS

One ~20 s step per message; see CLAUDE.md.

- [ ] Song presets (D-58), the Looper on, no P-6: each recalled, Play,
      scenes launched one by one. Played by the user (13 Dec 2026): "sounds
      pretty good, not ideal"; to tune by ear. The drums play the kit on part 1 (see the
      next item); the bass, chords and pad sound where written; tempo as
      set (121, 120, 172). Then the three easier ones (14 Dec 2026): Ride
      Song, Can You Feel It Song, Piano House Groove (139, 116, 124). Then
      the eight backing tracks, liked ("deep house is a bit wonky": its
      bass and stabs now on straight offbeats: "nice"). Then boom bap, trap,
      funk and disco funk ("nice, boom bap seems a bit off": its kick and
      bass now on the beat's halves, to hear again); then reggae,
      reggaeton, blues shuffle, Motown and rock; then eight jazz ones (hard
      bop, Coltrane pedal in triplets, Poinciana, brush ballad, boogaloo,
      Afro-Cuban, organ soul jazz, bebop: Coltrane "sounds good"; hard
      bop's bar-8 roll "robotic", now a quiet triplet pickup, to hear again; organ soul jazz "robotic", now
      varied, then "off the rhythm": time no longer nudged; its comping
      organ then "robotic": FullDraw Slow, smears and shouts; then neo-soul
      and blues "a bit off" (swing was twice a triplet's, now fixed in every
      jazz track and song; blues "sounds better now"), deep house "rough" (now softer sounds): to hear again; then the
      sound trial: Organ Soul Jazz, Reggae, Deep House with their sounds' own
      effects, a delay or compressor, a room each and panning ("much more
      like real music"), then the other 22 ("sounds good") and the six songs
      mixed the same way, the songs to hear; the red pad held in
      Organ Soul Jazz (rotary to fast), Reggae (a dub throw), Deep House,
      Techno, Trance and Synthwave (the whole mix filtered down), D-59; Afro-Cuban's clave
      quieter, its montuno on vibes; both to hear again); the bass under the soloist, the chords
      quiet, swing on the jazz ones; dense hats at 172 keep time. Then tuned by ear:
      levels, the Good Life bass's octave and pitches (read from Ableton's
      lanes), swing.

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
  - The `presets` branch writes `classics.json` in format 1: convert its
    presets to format 2 when it's merged (`schema::v1::into_v2`).
  - Next, after this merges: the nine effect types not yet offered (Bit
    crusher, Lo-fi radio, Telephone, Phonograph, Step pitch shifter, Ring
    mod, Step ring mod, Gate, Gated reverb). They come with format 3, so
    an older build opens such settings read-only, not dropping them.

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
