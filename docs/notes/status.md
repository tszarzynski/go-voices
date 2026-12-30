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

## To decide with the user

- [ ] **Part 8:** the app takes it off the keys but leaves its level alone,
      for Loop Mix. Should it be silenced too when the app doesn't play it?
      Check first whether Loop Mix sets part 8's level itself when it
      starts (it rewrites its parts' sounds). Kept as it is for the next
      release (18 Dec, "keep it as it is for this release"); the check
      waits for the next session at the keyboard.
- [ ] **↑/↓ on a knob:** a run of presses on one knob is one Undo step, however
      long apart. Keep, or a step per pause?
- [ ] **What Add Part copies:** now the selected part's sound and settings,
      effect and reverb send included. The user wants to discuss it.

## To check on the GO:KEYS

One ~20 s step per message; see CLAUDE.md.

- [ ] Looper Stop (own clock, a held pad playing): nothing rings on (29 Dec,
      `looper-stop-filters`). Part › Stop Sound from Effects too.

- [ ] Copy Part Settings with the chorus (fixed 29 Dec): part 1 with its
      Chorus send up, part 2 a sound that sends none of its own (88StageGrand)
      at 0; part 1's settings copied to part 2: the chorus is heard on it.

- [ ] Song presets and backing tracks (D-64), the Looper on, no P-6:
      each recalled, Play, scenes one by one; what was heard and changed is
      in `plans/classic-sounds.md`. Still to hear: Good Life's stabs (A, B,
      C); Piano House's lighter swing;
      Downtempo (15 Dec); round 1 (D-78), heard 29 Dec, the new ones liked:
      again Motown, Reggae, Jungle, Deep House, Trap's and Reggaeton's keys
      as fixed; Jungle (after "Sounds Fresh": the Jazz Kit's kick, rim and ride bell rolling softly, a nylon guitar through a reverse delay; "sounds good" 30 Dec), Liquid Funk (after "Liquid Nice": a two-step on the Analog Kit with a steady shaker, Garage Bass2, electric pianos only; "like it" 30 Dec) and Drum and Bass (the strong one: Doze Bass 1 over a sub, Polar Night up front, DirtyVoltage on the keys, a breakdown for the Break; "like it" 30 Dec) rewritten 29–30 Dec, drums shaped hit by hit; flams fixed in every track; the 11 jazz tracks a band each (30 Dec, uprights for the most acoustic, Snug Bass on Bossa, Downright on Spiritual, Organ Soul Jazz's organ held; "they all sound good" 30 Dec). Blues, Boom Bap and Neo-Soul still share a band (left for later, 30 Dec);
      the 34 sound drafts of 15-16 Dec (Organ Trio to Hide Groove) and the two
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

- **`main` not pushed** (29 Dec 2026): 250 commits ahead of GitHub: Safe
  to change, the Looper's disarm (D-58), Undo's names, the nine new
  effect types (D-59, heard), mutation testing's tests, the editor checked
  against the keyboard (D-60), values worded alike (D-61), Compare (D-62),
  the shell's redraws (D-63), the menu bar (D-70) and narrow part lanes, the star in the list only (D-73), Help on the web and the docs' home page (D-74; live on the site only once pushed), the built-in presets and their groups, the keyboard's tempo (D-71), effects' note values (D-72) and nothing matched by name (`presets` and `by-id`, merged 18 Dec), the design review's fixes and the tempo after a reconnect (`review-fixes`, merged 19 Dec, "merge"; the `ViewStore.take` check sits under invariant 33 unless the user says otherwise); pushed at the user's
  word. `just` and `just check-nostd` pass on it. The user's own settings (live, 99
  presets, and the 11 Dec backup) sent, shown and kept the same as before
  the effect rewrite, checked at 8edfe10 (14 Dec).
- **Built-in classic presets** (`plans/classic-sounds.md`): merged into
  `main` (18 Dec, "ok merge"); its decisions D-64 to D-69 and invariant 34. First cleanup
  done (D-68); presets in groups (D-69). The plan, agreed 14 Dec 2026:
  the songs made backing tracks where they fit (done 15 Dec); the Air
  presets made into good work, gently, none removed unheard; then the
  gaps; names in a final cleanup (no "Backing:" or "Song", each song
  with its tempo). To work on: Rip Groove C. Never heard: the released
  genre sounds (House Organ Bass to Warbly Tape Pad, ~25), All I Need's
  Strings, Moog, Guitar, Layer, Hide Lead. Everything new is a draft
  (D-67): only marked published, at the user's word, does it ship. For
  1.3.0 the eight one-key grooves only (19 Dec, "publish the grooves for
  1.3.0"); the backing tracks wait for the Looper, the rest to be heard.
  Renamed for their sound (D-75), each one's source in its `about`; read
  only, straight from the app, never kept (D-76, branch `renames`, 29 Dec).
  Saved settings only ever added to, the last 3 kept, none lost (D-77,
  `renames`, reviewed 29 Dec, its findings fixed), merged 29 Dec ("merge
  renames into main").
  "How some presets were made" in the guide, six published ones; its
  groove section waits in `plans/classic-sounds.md`, now that the grooves
  are published, for the user's word. Next: the screenshots that show old
  names retaken (README, presets, split, arrangement).

## The Looper (behind its switch)

What's left before it's released; history in `looper-backlog.md`.

- [ ] Parked (18 Dec, "park it"): the GO:KEYS and P-6 are known by their
      macOS name (`is_go_keys`, `is_p6_name`). Renamed in Audio MIDI
      Setup, the keyboard isn't auto-connected (connecting by hand works)
      and gets none of the Looper's notes. Before release: send the
      Looper's notes to the connected keyboard, not a name.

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

- **Tidier top level** (29 Dec, "park it fr later"): the four Rust crates into `crates/`, `overrides/` into `docs/`, leaving `apple`, `crates`, `docs`, `tools`; right after a merge, with no branch open.

- **The GO:KEYS hung on a preset** (16 Dec: House Groove, 253 layer edits
  over five parts of one sound; restart needed). Set aside 18 Dec: the
  user thinks it was their own mistake. If it comes back: is it the count,
  or one sound's layers rewritten five times? At 130 (three sounds) it didn't.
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
- Master EQ (no address in the map); different bend up and down ("niche").
- The Looper's live effects (Repeat, Drop, Filter); the P-6's pads, CTRL knobs.
- Seamless switching (Patch Remain instead); One Sound, One/Split/Layer (Add Part).
- A drum-kit preset marked on its lane.
