# Changelog

What changed for people using Go:Voices, newest first, in their words.
Every change merged into `main` adds a line under **Unreleased** in the
same commit; at a release, `/release` turns that section into
`docs/releases/vX.Y.Z.md` and starts a new one. Releases before 1.2 are
described in `docs/releases/`.

## Unreleased

### Added
- **Each effect type says what it does,** in a line under the Type menu,
  taken from Roland's JUNO-DS Parameter Guide.
- **Stop Sound in the Part menu.** Like Stop in Devices, it stops every
  note on every part at once, and it works from any window.
- **How some presets were made**, a new page in the guide: Phaser Rhodes,
  Bass and Rhodes Split, Acid Line, Hoover, Wobble Bass and 909 Kit
  Rebuilt, each with the record it comes from and the settings that make
  it.
- **The app sets the keyboard's tempo.** Recalling a preset or changing
  Tempo in Devices now sets the GO:KEYS's own tempo, so synced LFOs and
  layer delays play at the speed they were made for. Until now only the
  keyboard's tempo buttons moved them. Loop Mix plays at the same tempo, so
  it changes too.
- **Presets in groups:** the sidebar's Presets section has All Presets,
  then Yours, the presets you've saved, and Sound Presets, the ones that
  come with the app. All Presets lists them group by group.
- **Eight grooves** come with the app, in Sound Presets: Dub Techno,
  Funk, House, Synthwave Arp, Drum and Bass, Trip-Hop, Phaser Chop and
  Wonky Synth.
  Hold one key and each plays a whole groove (drums, bass and more) at its
  own tempo, which the app sets on the keyboard.
- **How the sound is made,** a docs page that follows a note from the key
  to the speakers (parts, layers, what moves them, effects), with diagrams
  and a "No sound?" checklist.
- The 30-second promo video, in the README and on the docs' home page.
- Nine more effect types: Ring mod, Step ring mod, Gate, Lo-fi radio,
  Telephone, Phonograph, Step pitch shifter, Gated reverb and Bit crusher.
  The step ring mod and step pitch shifter have bars you draw, as the
  slicer does. The type menu has a new Lo-fi group: Bit crusher, Lo-fi
  radio, Telephone and Phonograph, with Lo-fi noise and Lo-fi compress.
- For developers: **How the app is built** (the Rust core and its shells),
  and how the app talks to the keyboard, at the top of The GO:KEYS over
  MIDI, with diagrams.

### Changed
- **The app's own presets can't be changed.** They're listed under Sound
  Presets as the app comes with them, and you can't rename, update or
  delete them. Changed and saved, one becomes a new preset of your own,
  in Yours.
- **The app's presets are named for what they sound like.** Femme Rhodes
  is now Phaser Rhodes and Gypsy House Organ is 90s House Organ. The kits
  are now 808 Kit, 808 Kit with Long Bass, 909 Kit, EDM Kit 1 and Drum
  and Bass Kit.
- **Drum kits with silent keys are out of the sound list.** The JUNO-DS's
  808, 909, EDM Kit 1 and Drum&Bs kits use waves the GO:KEYS doesn't have,
  so picking one gave you a kit with no kick or snare. Play them through
  their presets, which have every key filled. Presets you saved with one
  of these kits still play it.
- A layer's routes now name their sources as a part's effect control
  does: "Bend (both pads)" instead of "Bend (silver pad)", and "Pedal"
  instead of "Pedal (CC 64)".
- **Help opens the guide on the web.** Help › Go:Voices Help (⌘?) opens
  the docs site in your browser instead of a Help window, and the guide
  now covers everything the window said.
- The docs' home page leads with what the app does and no longer says it
  twice, and its video plays in a 16:9 player instead of a taller one.
- The selected part no longer has a star. Star sounds in the sound list.
- **Another app's virtual MIDI port is no longer listed.** The app had to
  guess where to send to such a port, by finding one with the same name,
  and two ports can share a name. The GO:KEYS is listed and connects as
  before.
- **The menu bar has every shortcut.** File has New Preset, Save Preset
  and Save as New Preset; Edit has Search Sounds; a new Part menu picks a
  part, mutes one, steps through sounds and opens the Edit panel. Find and
  Replace, Spelling, Substitutions and the window tab items are gone, as
  nothing here used them. The preset, search and part items act in the
  main window and are greyed out while another window is in front.
- The Octave tooltip now gives Roland's name for where it's set, Zone
  Octave Shift (it said Part Octave Shift). The reverb and chorus
  switches' tooltips give theirs too.
- **Effect controls follow the keys.** The red pad now reaches an effect's
  controls even when every part through it is MIDI only. Before, it
  couldn't.
- **Undo takes back one drag at a time:** turning a knob twice, or dragging
  a range or a part's keys twice, is two steps. A stroke across the step
  LFO's or an effect pattern's bars is one.
- Settings and presets are kept in a new format that later versions of
  the app can't misread: every value is kept, effects by the keyboard's own
  numbers. Settings from 1.2.0 don't carry over, so this version starts
  without your favourites, recent sounds or presets. 1.2.0's copy is left
  as it was.
- The app keeps copies of your settings from the last three times it
  saved them, so a problem with them can be undone. If it can't read your
  settings, it keeps that copy for good, starts fresh and says so, then
  saves your changes as usual. Before, it said your changes were saved
  but kept none of them.
- Settings saved by a newer version of the app open without being saved
  over, and the app says so.
- In the Effects sheet, a part's menu names its choices as its Effect
  picker does: "No effect", or "Effect 3 only" when the effects are
  chained.
- A drum key's Alternate pan now reads L63…R63 and its Random pitch Off,
  ±1¢…±1200¢, as a layer's do. A layer's LFO rate and delay time show a
  dotted note as the effects do: 1/16. where they showed 1/16D.

### Fixed
- Changing the Text Size lays out the Edit panel at once. It used to keep
  its old width until you resized the window.
- Spacing is even across the windows: less empty room beside scroll bars
  that are always shown, list headings close to the sounds they head, the
  parts' names in line, and smaller buttons in the Effects and editor
  windows' headers.
- Scrolling is smooth in a full screen window. The blinking cursor in the
  search field held it to 10 frames a second, so the cursor no longer blinks
  in full screen.
- Scrolling fast through the sounds or presets is smoother, and the
  scroll bar no longer jumps. In All Presets, each group's heading stays
  at the top, as the sounds' do.
- In a narrow window, the lists show each sound's or preset's name whole,
  without the tags, numbers and details that wrapped or were cut short
  beside it. They're back when there's room.
- **Searching presets and waves works like searching sounds.** Every
  word you type has to appear, in any order, so "pad warm" finds Warm Pad
  Layer. Until now presets and the wave picker matched only the exact
  phrase.
- **A wave the app has no name for reads the same everywhere.** The Drum
  Kit Editor now calls it "Wave 1·2190", with its group, as the Layers
  editor does, where it said "Wave 2190".
- **The wave arrows in the Layers editor work from any wave.** On a wave
  that isn't in the list, they now step to the nearest one, as they do in
  the Drum Kit Editor. Until now they did nothing.
- **Reset Key keeps its tooltip.** When there's nothing to reset it fades
  like the other Reset buttons and still says why.
- **Following the drum you strike only follows real strikes.** The Drum
  Kit Editor could jump to the wrong key when the middle of a longer
  message from the keyboard looked like a note.
- **Copy Part Settings brings the chorus with it.** Copying a part's
  settings onto one with no chorus send gave it the send, but many sounds
  send nothing to the chorus on their own, so the copy stayed dry. The part
  now gets the chorus, as turning its Chorus knob up does.
- **Two waves keep their full names.** The wave picker showed "Wood Block L"
  and "Metal Vox L" (L for low) as "Wood Block" and "Metal Vox", as if each
  were half of a stereo pair. The app now tells stereo pairs apart by their
  wave numbers.
- **Effects set to a note value follow Tempo.** A delay at 1/4 or a
  tremolo at 1/8 now plays at the app's Tempo and changes with it. The
  GO:KEYS played them at 120 whatever its tempo, so the app now sends each
  one as a time in milliseconds or a rate in hertz. Most delays can't go
  past 1.3 seconds, so a long note value at a slow tempo is cut there.
- Compare stays held until you let go or change something. It could end
  on its own before, a moment after a drum kit was asked for.
- The Window menu no longer jumps as you open it. The editor, Effects,
  Help and About windows redraw only when something in them changes.
- A quick stroke across step bars sets every bar it crosses; some kept
  their old value.
- A drum key's dry level tooltip gives Roland's name for it, Tone Dry
  Send Level.
- A selected part that plays only a few keys shows its whole name. Its
  keys and buttons move to a second line, under the name, and the
  buttons become small icons. Before, they squeezed the name down to a
  couple of letters.

### Removed
- Eight presets the app came with: Rip Groove Bass, Rip Groove A and B
  (Rip Groove C stays); Flanged MS Lead, which was Femme MS-20 Lead with
  less reverb; All I Need Guitar and Strings; All I Need Wurly, which is
  All I Need Layer without its strings; and Dreamy Rhodes, close to Femme
  Rhodes.

### Behind the Experimental switch (not in release notes)
- **The Looper is easier to get to:** a Looper button beside Effects in the
  main window. Presets with loops have a loop icon in the list, and picking
  one opens the Looper. The arrow keys still move through the list.
- The Looper's header no longer starts with GO:KEYS or P-6. It shows the beat
  dots, then Play, then the tempo. With a P-6 connected, "Playback controlled
  by P-6" is in Play's place.
- The P-6's tempo no longer jumps between two numbers, such as 165 and 166,
  while it's set to one.
- **The Looper window is quieter:** no Playing or Stopped beside Play, as
  the beat dots, now next to it, show it; a track says where it records
  from only while a P-6 is connected; and one with no part shows its slots
  alone, and can't be selected, unless it has clips or is armed or muted.
- When the Looper stops (Stop, the P-6 stopping or unplugged, or the Looper switched off), every
  sound on the keyboard stops too, as with Stop Sound, so no note keeps
  ringing.
- **The Looper:** recalling a preset disarms every track, so the P-6 plays
  none of the new preset's parts until one is armed. A one-shot can stop
  its part when it ends (Then Stop, in the clip's menu), for endings, and
  can be switched while it plays. The GO:KEYS's own tempo follows the
  P-6's, so synced LFOs and delays keep time with it. A scene made only of
  fills plays over the band instead of stopping the other parts.
- **Backing tracks** for the Looper, added the first time it's switched on
  and hidden while it's off (a copy you save stays), each named with its
  tempo and its clips set out in scenes from intro to breakdown: modal
  jazz, ii–V–I loops, bossa nova, neo-soul, downtempo, deep house, piano
  house, 90s house, acid, Detroit and Berlin techno, trance, drum and bass,
  liquid funk, jungle, synthwave, boom bap, trap, funk, disco funk, reggae, reggaeton, an
  8-bar blues shuffle, Motown and rock, and eight more jazz feels taken from
  great players and bands (hard bop, a Coltrane pedal point, Ahmad Jamal's
  rolling toms, a brush ballad, boogaloo, Afro-Cuban, organ soul jazz,
  bebop), each named with its tempo. Their drums play 4-bar phrases with a crash
  and a fill at the end, and a last scene, Fill, plays a fill once and goes
  back to the groove. An Ending scene plays a last hit, and the band stops. They're mostly drums and bass, with quiet chords in some
  scenes and a solo sound on the keys. Each bass clip is named after the
  chords it plays. No two of them share their bass or chord sound, apart from the jazz
  tracks, Blues Shuffle, Boom Bap and Neo-Soul.

## 1.2.0 (11 December 2026)

Notes: `docs/releases/v1.2.0.md`.

### Added
- **Undo and Redo** (⌘Z, ⇧⌘Z) for every change a preset keeps: sounds,
  settings, parts and keys, layer and drum edits, effects, and presets saved,
  updated, renamed or deleted. The Edit menu says what each would do.
- When a new sound replaces a part's layer or drum edits, a line above the
  sound list says so, with an Undo button.
- While you type in a field, ⌘Z undoes the typing first, then the app's
  changes.

### Changed
- Parts the app no longer plays are silenced on the keyboard, not only taken
  off the keys: MIDI on their channels plays nothing.
- A part that moves or is copied keeps its reverb send, as it keeps its
  effect (removing part 1 no longer changes the next part's send).
- Settings are saved half a second after a change, and when the app quits or
  goes to the background, instead of after every step of a knob.
- The keyboard sheet is the **Devices** sheet; its GO:KEYS settings are one
  card. The menu bar has one item per window.
- Every tool window (Effects, the Layers and Drum Kit editors) has the same
  layout: a header with the window's actions, what you pick from below it,
  then the settings.
- Settings cards are all the same least height, and cards side by side are
  as tall as each other.
- Clearer look: orange only for what's selected; buttons that get you about
  are quiet; settings switched off show as inactive; right-click menus
  follow one set of rules.
- Names tidied: Stop Sound, Reset Effects, Reset Layers, the **Changes** tab,
  From sound.
- A layer following a modulation route is set Off, On or Reverse from a row
  of choices.

### Removed
- **Back to One Sound,** in the preset's menu: Remove (on a lane) and New
  with This Sound do it more safely, and Undo brings anything back.

### Behind the Experimental switch (not in release notes)
- **The Looper** (About › Experimental, off by default): clips per part and
  scenes, recording from the P-6 or the keys, Capture, overdub, one-shots,
  quantise and double, songs kept in presets, its own clock without a P-6,
  and Undo for clips and tracks.
