# Decisions

What was decided, why, and when, in the user's words where they were
recorded. Read before proposing features or changing behaviour.

Each decision has a number (D-n): cite it in commits that act on it. A
decision is never edited away. When it changes, mark it *superseded by
D-m* and add the new one at the end of its section with the next free
number, so the reasoning stays. A decision is accepted unless it says
otherwise. Items
marked **(invariant n)** are rules that must always hold, each listed with
what enforces it in `invariants.md`.

Renumbered 16 Dec 2026, before merging into `main`, which had used the
same numbers first: the `presets` branch's commits before then cite D-58
to D-63 for what are now D-64 to D-69 (in order), and invariant 32 for
what is now invariant 34.
Settled ones moved out are in `decisions-archive.md`. Open work is in `status.md`; the UI's rules in full are in
`../design-system.md` (Rules).

## Scope

- **D-1** · **The app exposes and edits what the GO:KEYS already does; it doesn't add
  instrument features** (4 Dec 2026: "the app is to modify and access
  existing functionality … not create completely new ones atm"). So no
  Local Off with the app playing notes, no arpeggiator, no stepped glide.
  Prefer exposing JUNO-DS/GO:KEYS parameters that exist; flag anything
  where the app generates or processes MIDI. A default, not a hard rule:
  the user can make exceptions (confirmed 10 Dec 2026), so not an invariant.
  - The Looper is the exception, built at the user's ask, and kept behind a
    feature switch (About › Experimental, off by default) until released.
- **D-2** (Mac only for now): in `decisions-archive.md`.
- **D-3** · **Up to 7 parts** (7 Dec 2026, released in 1.1.0; the ceiling confirmed
  10 Dec 2026): Loop Mix takes parts 8, 9 and 11–16, so 1–7 are the free
  run. Parts 1–7 the app doesn't play are silenced (level 0) and off the
  keys, so MIDI on their channels plays nothing. **(invariant 4)** Part 8 is
  only taken off the keys, never silenced: whether that's right is open
  (`status.md`); kept so for the release after 1.2.0 (18 Dec 2026).

## How the code is split

- **D-4** · **The core makes every decision; the shell only draws and passes things
  through.** MIDI framing, pacing and every SysEx byte are the core's
  (crux-midi `wire`, `Outbox`). **(invariant 5)**
- **D-5** · **The core works in values; the shell words them** (`Wording.swift`).
  All text on screen that isn't chrome comes from the core.
- **D-6** · **Drum kit and layers stay separate in code** (6 Dec 2026: "keep the clean
  separation between kit and layers views in code. they display in same
  window but do not merge them in any way"): their own view models, events
  and resets, even in one window. **(invariant 10)**
- **D-7** · **One home for each word, symbol and piece of UI**: core labels in
  `shared/src/words.rs`, app words in `Wording`, symbols in `Symbol`, text
  and icon sizes in `GoKeysText`/`GoKeysIcon`; UI written twice becomes a
  component. The user called a narrow fix lazy: sweep the whole app.
  One name for one thing: "Bend (both pads)" and "Pedal" wherever a
  source is chosen (19 Dec 2026, the design review). **(invariant 11)**
- **D-8** · **crux-midi is shared with other projects:** changes to it stay additive
  and tidy; it's used by tag.
- **D-63** · **The shell redraws only what changed** (15 Dec 2026, "yes fix
  it and make sure we remember this decision for the future"): the core
  sends the whole view model after every change (Crux's way) and the
  shell's `ViewStore` takes in each field only when it changes; each
  window's root and the menus read only their own fields and pass values
  down. Found as the Window menu jumping: the app's body read the whole
  model, so every render (each Looper bar) rebuilt the menu bar. Invariant
  33 checks it. The main window still reads the whole model (most of it
  shows there); splitting it is a later step.

## MIDI and the keyboard

Facts, with how each was checked, are in `../go-keys-midi.md` and
`../hardware.md`. The ones that shape the code:

- **D-9** · Sounds go by bank select and program change; part settings and layers by
  DT1 SysEx to the temporary performance.
- **D-10** · **One message every 10 ms per keyboard:** faster bursts lose messages over
  Bluetooth. A newer write to the same place replaces one still waiting.
  **(invariant 2)**
- **D-11** · **Values of several bytes are read and written whole:** the keyboard
  ignores part of one. **(invariant 3)**
- **D-12** · **Patch Remain** is switched on at connect: held notes keep their sound
  when a part's sound changes (replaced seamless switching, 5 Dec 2026).
- **D-13** · A part's default effect and reverb send depend on its place (reverb send
  50, 60, 75 …), so **a part that moves or is copied keeps its own as a
  change**; a setup then has one form: no edit equals its part's default.
  **(invariant 7)**
- **D-14** · The GO:KEYS sends no MIDI clock, only Start/Stop with Loop Mix: without a
  P-6 the Looper runs its own clock at the keyboard's Tempo (probed 9 Dec
  2026).
- **D-65** · **An effect's controls listen on a part the keys play** (14 Dec
  2026, "let's try A"): the pads send only on those parts' channels, so an
  effect whose parts are all MIDI only (a backing track's, played by the
  Looper) listens on the first part the keys play, and the red pad still
  moves it; with a part through it on the keys, on the first such. Written
  again whenever which parts the keys play changes (MIDI only, a track
  armed for the keys).
- **D-60** (an invariant, 15 Dec 2026): in `decisions-archive.md`.

- **D-71** · **The app sets the keyboard's own tempo by its buttons**
  (16 Dec 2026, "yes go, build it"): synced rates follow only the panel's
  tempo, which neither a write nor MIDI clock sets, but pressing its tempo
  buttons over MIDI does, a bpm a press (as GO:Plus does; heard). Whatever
  sets the app's Tempo (every preset recalled, the Devices knob, Undo)
  aims the panel at it: read, press the difference, read back; one
  target, turned to at the newest read's answer; a read unanswered in 3 s
  asked again; given up after two rounds that moved nothing, or 3 retries. Left alone till the app's is
  set. Loop Mix follows ("accept and document"); so does the P-6 leading
  ("yes do it"), its tempo held to whole numbers, followed at bar lines;
  unplugged, the app's own again (heard: "works", "it went back").
  Invariant 16 widened to the two buttons. Review fixes heard (16 Dec).
- **D-72** · **Effects' note values follow the Tempo, written as times**
  (16 Dec 2026, "i do rather fix the real issue", "yes go, build it"):
  the keyboard plays them at a fixed 120 whatever either tempo (probed).
  The app keeps the note and writes its ms or Hz at its Tempo (the P-6's
  while it leads), and again when the Tempo moves: only those settings,
  so the effect plays on. Cut at 1300 ms (2600 long) and 0.05–10 Hz. An
  unset Tempo counts as 120 (the default; reading the panel's was the
  other choice). The sound's own effects stay at 120. Heard 16 Dec: a Delay at 1/4
  between 70 and 170, a Super filter's sweep, the P-6 leading and unplugged.

## Sounds, parts and presets

- **D-15** · **Picking a sound keeps the Part tab's settings, and resets the sound's
  layer and drum edits** (the keyboard starts the new sound as made). The
  app says so when edits are replaced, with Undo.
- **D-16** · **Add Part copies the selected part** (its sound and settings, effect and
  reverb send included). Broadly right, but the user wants to discuss what it
  should copy (`status.md`).
- **D-17** · **A preset keeps everything about an arrangement** but the keyboard's Keys
  settings (velocity, curve, master tune, transpose), which belong to the
  keyboard.
- **D-18** · Labels are a synth player's words; each tooltip ends with Roland's name
  for the setting (5 Dec 2026: "i like your idea with tooltips";
  `shared/src/roland.rs`).
- **D-19** · Mute is kept in presets; solo isn't.
- **D-53 to D-57** (safe to change, 11 Dec 2026): in `decisions-archive.md`.
- **D-77** · **Saved settings only ever added to; none lost** (29 Dec 2026,
  "go with plan b but be careful", "3 backups enough"): no conversions
  (D-76). A field or case is never renamed, removed, retyped or given
  another meaning; each addition is a new format number, its schema frozen
  (`schema/frozen/`, a test and `just` refuse anything else). A build reads
  every format up to its own; a later one opens read-only, said so. Each
  launch that saves keeps what it read: the last 3 (`backup.0` to `.2`); an
  unreadable file kept for good, the app starting fresh, said so. No sound
  is ever taken out of the catalogue ("drop it, add the catalogue check"):
  hidden instead. Looper settings kept only once changed.
- **D-59** · **An effect type is one entry, its settings known by number**
  (14 Dec 2026, "make sure to do it in a clean way so we do not have
  issues like previously with array positional references"). Each
  setting is known by its parameter's number (`mfx::Slot`) everywhere,
  never its place in the list; it names its own card, and the type its
  effect controls and its pattern's words. No table keyed by a type's or
  a setting's name, so a type added is one entry. Locked first by a
  snapshot of every type as shown, sent and kept, unchanged by the move.
  Then the nine types the app didn't offer (spec approved 14 Dec, "yes
  go, but be careful not to break anything"): laid out by the Parameter
  Guide's lists, as the factory scan found every type; a Lo-fi group in
  the menu, with Lo-fi noise and Lo-fi compress moved into it. The
  keyboard doesn't load a type's starting values when it's set over MIDI
  (probed, at the user's word), so they're the INTEGRA-7 Editor's for
  Ring mod, Gate and Bit crusher and the app's own for the rest, to hear.
- **D-61** · **A value reads the same wherever it's shown** (15 Dec 2026,
  "yes, match them as recommended"): a drum key's Alternate pan and
  Random pitch as a layer's (L63…R63; Off, ±1¢…), and a dotted note
  "1/16." in layers as in effects, the layers taking the effects' list.
- **D-62** · **Only what the user does ends a Compare** (15 Dec 2026,
  "of course"): launch, a kit read's check and the Looper's own clock
  leave it held; they ended it by accident since Compare was rewritten.
## Undo (10 December 2026)

D-20 to D-29: in `decisions-archive.md`.

## The Looper (behind its switch)

- **D-30 to D-34, D-58, D-66, D-68** (the Looper's start, its arms and
  one-shots, the library's first cleanup): in `decisions-archive.md`.
- **D-80** · **A preset with loops opens the Looper when picked** (31 Dec 2026,
  "yes, open the looper automatically"), the main window keeping the keyboard;
  marked in the list; Looper beside Effects. All only while it's on (D-43).
- **D-76** · **The app's presets are the app's, read-only** (29 Dec 2026,
  replacing D-69's marks and D-75's renames: "app presets are app
  presets. user does not change them. if they do they go to user
  presets", "no hiding, keep it simple", "we do not care about
  migrations at all", "everything has an id and a clear way to
  distinguish my presets from demo presets"). Read from `classics.json`
  at each launch, never copied into the library or saved; each known by
  its id there (`PresetId::App`), the person's by a random UUID made
  when it's saved, never reused (`Mine`; 29 Dec, "we should be using
  some uuids").
  Recalled and stepped through like the person's; never renamed, updated
  or deleted. A change saved goes to Yours as a new preset, the app's
  name suggested; from then on separate, no link back. Settings keep
  only the person's presets. No conversion of older settings ("remove
  all migration code"): 1.2.0's aren't read; unreadable ones are put
  aside, and the app starts fresh and says so.
- **D-69** · **Presets in groups** (15 Dec 2026, "go"; "it is a grouping
  really"; "do not put behaviour in name"): the sidebar's own Presets
  section ("go with a"): All Presets, Yours, Sound Presets, Backing
  Tracks, Drafts (each draft also in its kind's list, with a Draft
  label), each with an icon; one with none left out, but Yours. All
  Presets lists them group by group, each under its name, as sounds are
  by category. The app's carry their kind in `classics.json`, songs
  named "Ride, 139 bpm"; matched by id only, never by name ("we never
  fucking ever reference anything by name!"). Saved as new: Yours.
- **D-75** · **The app's presets named for their sound** (18 Dec 2026,
  "looks good", "option 1. go"): no record or artist in a name; the source
  kept in each preset's `about` (never shown). Backing tracks name key and
  tempo, the tempo only a suggestion ("bpms are only suggestions", 29
  Dec). A name changed in the list is simply the new name (D-76).
- **D-79** · **Kits with silent keys only through their presets** (30 Dec 2026,
  "take out empty kits and only keep presets"): 808, 909, EDM Kit 1, Drum&Bs kept
  in the catalogue, in no list. Their presets lose D-75's "Full"/"Rebuilt" ("rename,
  keep all"): 808 Kit, 808 Kit with Long Bass, 909 Kit, EDM Kit 1 (30 Dec).
- **D-67** · **Presets are drafts until published** (14 Dec 2026, option
  A: "i want to have a full control that nothing gets published
  accidentally"): each preset the app comes with is a draft unless it's
  marked with the release it first came with; drafts only in a build from
  source, never a release (invariant 34). The 48 released are marked
  1.0.1. Marking one published is a commit of its own, saying why.
- **D-78** · **Each backing track its own band** (29 Dec 2026, "some of them
  sound a bit samey"; 30 Dec: "not strictly forbidden to share… but
  encouraged to use different… the sound quality is key"): a different
  bass and chord sound in each where it sounds as good; the better sound
  wins. `songs.py` lists the ones shared (`distinct`).
- **D-64** · **Song presets** (13 Dec 2026): app presets with Looper clips
  (Good Life, Gypsy Woman, Amen Roller; then Ride, Can You Feel It, Piano
  House Groove, the two ours made backing tracks 15 Dec; then "Backing: …"
  tracks, "mostly drums and bass lines", chords quiet and in some scenes,
  each section's chords in its bass clip's name), written as step grids in
  `tools/songs/songs.py`. Listed only while the Looper is on (D-76:
  never kept; a copy saved is the person's, shown). The four with the records'
  hooks (Good Life, Gypsy Woman, Ride, Can You Feel It) don't ship (16 Dec
  2026, "my own presets"): no Demo Songs; a "demo" kept is the person's.

## UI

The rules in full, with their components, are in `../design-system.md`. The
ones the user has had to repeat:

- **D-35** (cards one height, invariant 13): in `decisions-archive.md`.
- **D-36** · **Part and track numbers are always `[n]`,** never rings or badges
  (9 Dec 2026: "strong no… square brackets always"). **(invariant 14)**
- **D-37** · **No borders or outlines; no amber in pictures** (the selected part's
  orange is too strong for diagrams; pick out with silver).
- **D-38** · **A switch is a label plus one Off/On pad,** silver on On, only for a real
  on/off. Two or three values are a choice row or menu; actions (Play) stay
  wine, their state in a readout.
- **D-39** · **Diagram lines stay dotted;** a path is picked out by fading the rest,
  never by a solid or thicker line (8 Dec 2026).
- **D-40** · **Repeated live information is fine** (a value on every row): don't
  propose hiding it as noise.
- **D-41** · Window names say what they are (Layers Editor, Drum Kit Editor), never
  generic ("Sound window").
- **D-70** · **Every shortcut has a menu item** (16 Dec 2026, "looks good"):
  File holds the preset (New, Save, Save as New), Edit has Search Sounds
  instead of macOS's Find, Spelling and text submenus, and a Part menu picks,
  mutes (a submenu), steps sounds and opens Edit; window tabs off. A
  shortcut on a hidden button can't be found. Those items act only in the
  main window, with no sheet or question over it ("only main window should
  have all options"): its questions show there, and in an editor they'd end
  a layer's solo.
  (D-70, not D-64: `presets` holds D-64 to D-69.)
- **D-73** · **The favourite star is the sound list's alone** (16 Dec 2026, "we
  remove fav buttons from part … and only keep in browser"): the lanes
  have none. A selected part too narrow for its round buttons puts its
  keys and bare buttons under its name. (D-73: `presets` holds D-71, D-72.)

## Docs

- **D-74** · **Help is the guide on the web** (16 Dec 2026, "everything should
  be covered on github help pages"): no Help window; ⌘? opens the docs site. No
  Looper item ("remove that looper help button"); its page stays off (D-43).
- **D-42** · The docs site borrows the app's colours and type, not its controls: plain
  buttons, no pad textures (6 Dec 2026: "you overdid it a bit").
- **D-43** · Nothing about the Looper or the P-6 on the published site or in Help shown
  while the Looper is off (10 Dec 2026). Its text goes in
  `docs/guide/looper.md`, unpublished; it holds all of Help's Looper text
  since D-74 (16 Dec 2026: published unlisted, then off again, "fix it with 1").
- **D-44** · User-facing docs are plain and neutral; release notes are where changes
  from earlier versions are described.
- **D-51** · How the sound is made (a note from key to output, with diagrams) is a docs
  page, first under Using the app; not in Help, which "does not need this
  level of detail" (11 Dec 2026). Its diagrams are SVG in the page, drawn
  by `tools/diagrams/build.py` in the docs' colours and type; only the
  keyboard's oddities that explain a silence, the rest linked.
- **D-52** · How the app is built is a docs page under Development; how the app talks
  to the keyboard opens The GO:KEYS over MIDI (11 Dec 2026). Other platforms
  appear as one dashed "another platform" box, not named with their status:
  public docs show what exists, not the roadmap.

## Not doing

With the reason; also listed in `status.md`.

- **D-45** · Master EQ: the JUNO-DS map gives it no address.
- **D-46** · Different bend up and down: "sounds niche" (5 Dec 2026).
- **D-47** · The kit's own effect in the Effects window: Effect 1 and 2 already work on
  a kit's part.
- **D-48, D-50** (seamless switching; Back to One Sound): in `decisions-archive.md`.
- **D-49** · A drum-kit preset marked on its lane in the presets' maps (10 Dec 2026).
