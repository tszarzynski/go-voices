# Go:Voices: browse and select GO:KEYS sounds over BLE MIDI

> **History.** The first plan and the build log up to 1.0, kept as a record of what was built and heard on the keyboard. `- [-]` marks an item parked or dropped. Anything still open is in [status.md](../status.md); decisions that still hold are in [decisions.md](../decisions.md).

## Outcome
On the Mac (iPhone and iPad are parked: see "iOS parked"), you browse, search and tap any of the ~1,380 GO:KEYS voices (JUNO-DS and GM2) and the keyboard switches to it over Bluetooth MIDI.

## Acceptance checks
- The catalogue imports every row of GO-sounds.md, and bad rows are reported — unit: catalogue import tests {#catalogue-import}
- A search for "warm pad" finds Warm Pad patches and the SPD category, prefix matches first — unit: catalogue search tests {#search}
- Selecting a voice sends CC0 MSB, CC32 LSB and PC (pc-1) on the chosen channel to each connected keyboard — unit: shared select tests {#select-bytes}
- A selection made while disconnected is sent once a keyboard connects — unit: shared queued-send test {#queued-send}
- Favourites, recents and the channel persist across launches — unit: shared storage tests {#persistence}
- The earlier app behaves as before on crux-midi: all of its checks pass — integration, done once when crux-midi was extracted, in that app's own repo (historical: nothing here re-runs it) {#cd-unchanged}
- The app builds for macOS (iOS parked) — integration: just apple build {#apple-builds}
- On the GO:KEYS, voices from the JUNO-DS, GM2 and drum banks change the sound, from the Mac (iOS parked) — manual {#hardware-sound}
- In Split or Layer mode the keyboard plays one sound on the lower keys and another on the upper keys (or both on every key), with a chosen split point and octave per half; Single restores one sound — manual: on the GO:KEYS; unit: SysEx bytes and app tests {#split-layer}
- The Edit panel changes the edited part's level, pan, voice, legato and glide audibly, keeps them across sound changes and reconnects, and resets them; touch curve and fixed velocity apply to the whole keyboard — manual: on the GO:KEYS; unit: settings bytes and app tests {#edit-mix-play}
- The app has a clean, flat look after the GO:KEYS (red body or a dark one, grey panels, the selected part lit like its display), places are browsed in a sidebar tree with full names (banks open to their categories, with counts), and every earlier action is still reachable — manual: screenshot review {#device-look}

## Context
The GO:KEYS (GO-61K) panel exposes only a fraction of its engine. goplus (`~/Sites/goplus`) showed that the rest is reachable over MIDI: about 1,380 JUNO-DS and GM2 patches are listed in `goplus/GO-sounds.md` (name | category | MSB | LSB | PC). Today you browse them with a CLI or a TouchOSC jog wheel. The goal is a clean app that lets you browse, search and tap a voice to send it to the keyboard over Bluetooth MIDI.

Decided with you:
- **A Crux core, with the same pattern as the earlier app.** It already handles MIDI device listing, connecting, reconnecting, attempt numbers and stale events in Rust (that app's `shared/src/app.rs` and `shared/src/effects/midi.rs`, not this repo's).
- **A native SwiftUI app for iPhone, iPad and Mac.** Native shells get Crux's generated `Core` and `EffectHandler`, so no hand-written port is needed as it would be for Dart. Android can be added later on the same core: the earlier app's `MidiShell.kt` and `BleScanner.kt` are ready to adapt.

## Approach

### 1. Extract the MIDI connection logic in the earlier app into a library (publishable later)
The connection code in the earlier app's `shared/src/app.rs` is already separate from the chord logic, so it can move into a library rather than be copied.
- New crate `libs/crux-midi` in the earlier app (MIT OR Apache-2.0, no_std, no app dependencies). It contains:
  - the effect types moved from the earlier app's `shared/src/effects/midi.rs`: `WatchDevices`, `ConnectMidi`, `DisconnectMidi`, `ForgetDevice`, `ScanBluetooth`, `StopBluetoothScan`, `OpenBluetoothSettings`, `MidiDevice`, `Connection`, `ScanEvent` and `MidiError`;
  - a new **`SendMidi { device_id, bytes }`** notify operation, for output;
  - a `Connections` component that holds the `devices`, `links`, `no_auto_connect`, `attempts`, `scan`, `found` and `status` state, and the functions `set_devices`, `auto_connect`, `connect`, `close_link`, `on_link`, `start_scan`, `stop_scan` and `on_scan` from the earlier app's `shared/src/app.rs:236-400`. It has its own `Event` and `Effect` and is composed into a parent app with Crux's `Command::map_event` / `map_effect`. It reports incoming `Bytes` and the end of a link back to the parent, so the earlier app can keep calling `detector.feed` and `release`.
- The earlier app's `shared` then depends on `crux-midi`. Behaviour must not change: its existing tests and wire fixtures (its `shared/tests/json_wire.rs`) pass unchanged, or with a reviewed diff that only adds `SendMidi`. Its shells don't change: `Connections` is generic over the app's `Effect`.
- Work on a branch in the earlier app. Your uncommitted `libs/eg-ttf-atlas` changes stay untouched. Follow the repo's CLAUDE.md: `just`, `just check-nostd`, `just apple build`, `just android build`, `just flutter-test`, `just cardputer build` and `just cardputer clippy`. Keep the crux pin `974d2a9`.

### 2. New repo `~/Sites/go-voices`, with the same layout as the earlier app
```
go-voices/
  Cargo.toml          workspace; crux pin 974d2a9, the same as the earlier app
  catalogue/          no_std crate: Patch {name, category, msb, lsb, pc}, Bank, Category, search
    data/patches.tsv  generated once from goplus/GO-sounds.md, checked in
  tools/import-sounds converts GO-sounds.md to CSV; validates rows and reports bad ones (e.g. "PNO | 0 | 68")
  shared/             Crux app GoVoices: composes crux_midi::Connections and the catalogue
  shared_ffi/         BoltFFI 0.30.1 + codegen bin (copied from the earlier app's shared_ffi)
  apple/              XcodeGen project.yml, Justfile (typegen → boltffi pack apple → xcodegen → xcodebuild)
    GoVoices/         SwiftUI app (macOS 15; the iOS code is parked)
  docs/notes/plans/go-voices.md   spec
```
`crux-midi` was first a path dependency on the earlier app's `libs/crux-midi`. It's now its own repo, and the workspace takes it from git (github.com/tszarzynski/crux-midi, tag v0.2.0; see {#crux-midi-shared}).

### 3. Core behaviour (`shared`)
- **Catalogue**: `patches.tsv` is embedded with `include_str!` and parsed once. Categories use the goplus `PATCH_CATEGORIES` codes, with display names (PNO → Piano, SBS → Synth Bass, …). Bank groups: JUNO-DS (MSB 87), GM2 (121) and Drums (86/120).
- **Events**: `Start`, `Search(String)`, `Open(Place)` (a place in the sidebar tree: All, Favourites, Recent, a bank or a category), `Select(patch_id)`, `Next`/`Previous` (step through the list, like the TouchOSC wheel), `ToggleFavourite(id)` and `SetChannel(1..=16)`; for splits and the Edit panel `SetMode`, `EditHalf`, `SetSplitPoint`, `ToggleEditor`, `SetControl`, `ResetControl` and `ResetPart`; plus the connection events, which are forwarded.
- **Search**: case-insensitive token match on the name and the category name, so "warm pad" matches "Warm Pad 2" and pads in SPD. Prefix matches come first, then catalogue order.
- **Sending**: `Select` sends one `SendMidi` to each connected device: `Bn 00 msb`, `Bn 20 lsb`, `Cn pc-1` on the chosen channel (default 1). goplus's `--patch` sets the same values; with one sound they go as plain channel messages, and in a split or layer each part's patch is also written with SysEx (`go_keys.rs`). If nothing is connected, the selection is kept and sent when a device connects.
- **Persistence**: favourites, recents (the last 20), the channel, the sounds, the split and the edits go through `LoadSettings`/`SaveSettings` as JSON (`settings.rs`), which tolerates added and removed fields. The shell keeps the JSON in `UserDefaults`.
- **View model**: all text on screen comes from the core (the earlier app's rule): rows, counts, the connection label and errors.

### 4. Apple shell (`apple/GoVoices`)
- **`MidiShell.swift`**, adapted from the earlier app's `MidiShell.swift`. It compiles against each app's generated `App` module, so it is adapted rather than shared. Changes:
  - `AppKit`/`NSWorkspace` go behind `#if os(macOS)`.
  - `sendMidi`: from the device's source, find its entity (`MIDIEndpointGetEntity`), then that entity's destination (`MIDIEntityGetDestination`). Create an output port and send with `MIDISendEventList` (MIDI 1.0 UMP) or `MIDISend`.
  - `openBluetoothSettings`: on macOS it opens Audio MIDI Setup, as now. On iOS it presents Apple's `CABTMIDICentralViewController` (CoreAudioKit), the system BLE MIDI pairing screen. After pairing, the keyboard shows up as an ordinary CoreMIDI device, the core auto-connects it, and later launches reconnect without the sheet. The core starts with `bluetooth_scan: false` on both platforms.
- **UI** (SwiftUI, `NavigationSplitView` on iPad and Mac, a stack on iPhone):
  - Toolbar: a connection pill (● GO:KEYS MIDI / Connecting… / Not connected). Tapping it opens a devices sheet with the list, connect/disconnect and "Pair Bluetooth keyboard…".
  - `.searchable` field. Category chips in a horizontal scroll; bank picker (All · JUNO-DS · GM2 · Drums).
  - A `List` with sections per category. Each row shows the name, a monospaced `87·64·004` caption and a favourite star. The current voice is highlighted; tap to send.
  - A bottom bar with ◀ current voice ▶ and large targets, so you can step through the results with one hand on the keys. On Mac and iPad, ↑/↓ and Return also work.
  - Tabs or a sidebar for All / Favourites / Recent. Design tokens are carried over from the earlier app's design. Light and dark.
- Info.plist: `NSBluetoothAlwaysUsageDescription` (needed by the iOS pairing sheet). Bundle id prefix `com.tszarzynski.govoices`.

### Not in v1
- Android (later, on the same core).
- Sound preview via SysEx (`SOUND_DEMO_SWITCH` in goplus).
- Parts, splits and layers.

## Decisions
- Crux core in the earlier app's pattern (the person chose it over pure Dart).
- Native SwiftUI for iPhone, iPad and Mac instead of Flutter: native shells get Crux's generated Core and EffectHandler (the person suggested native, then chose Apple only).
- MIDI connection logic is extracted from the earlier app into libs/crux-midi rather than copied (the person pointed to the earlier app for reuse).
- Voices are sent with Bank Select + Program Change, not SysEx.
- Splits and layers through Roland DT1 SysEx to the temporary performance's parts and zones, as GO:Plus does; the person chose Split + Layer, an Upper/Lower toggle, and a split point with octave per half.
- Blume tracked the work at first ("Always in this project"); the person has since removed it.
- Redesign after the GO:KEYS hardware (the person: "i would like it to look more like the device itself"): keep all 39 category chips, one fixed look (no light/dark), no on-screen piano keys. The display sits at the bottom with − and +, in thumb reach.
- Simplified after the first pass (the person: "now it looks a little bit too rich. all the filtering chips should be visible without scrolling. think more like Ableton live ui. clean and simple"): flat grey controls with red only for what's selected, no grille, glows or round buttons; one-line rows.
- Tree instead of filter chips (the person: "i do not like the acronyms for filters. would be better to use full names as it is difficult to understand. i am also thinking that a tree view could be cleaner", then chose "Sidebar tree + list"): All sounds, Favourites, Recent, then each bank opening to its categories, with counts. One `Open(Place)` event replaces the tab, bank and category filters. Below 620 pt wide (iPhone) the tree and the list take turns, with a back arrow; typing a search shows the list. Search looks within the selected place.

## Why these choices
- **Native with Crux**: the shell calls Crux's generated `Core` and `EffectHandler` directly, as `apple/` in the earlier app does. Flutter would need `core.dart`, a hand port of the effect loop (its own header says "Crux has no Dart generator").
- **CoreMIDI and CABTMIDICentralViewController rather than our own BLE stack**: Apple's documented way to pair BLE MIDI on iOS. A paired device is then a normal CoreMIDI endpoint, which the existing shell already handles. No third-party BLE library is needed.
- **Bank Select and Program Change rather than SysEx DT1**: three standard messages. No model ID, and no read-modify-write of the part block as in goplus's `part_set` (`goplus.py:644`).
- **Extract `crux-midi` rather than copy it**: one tested connection state machine (attempt numbers, stale connects, rescans) for both apps and any later shell. It fits your plan to publish reusable crates.
- **Catalogue as CSV generated from GO-sounds.md**: the community data stays the source, the import can be repeated, and bad rows fail the import instead of reaching the app.

## Tasks
### Plan
- [x] Explore goplus and the earlier app; agree platform and architecture {#explore}
### Build
- [x] Branch the earlier app; create `libs/crux-midi` (effects, `Connections`, `SendMidi`) {#crux-midi}
- [x] Refactor the earlier app's `shared` onto `crux-midi`; all the earlier app's checks pass {#cd-refactor}
- [x] Scaffold `go-voices` (workspace, `shared_ffi`, apple project.yml + Justfile for iOS and macOS) {#scaffold}
- [x] `tools/import-sounds` + `catalogue` crate with search {#catalogue}
- [x] `shared` GoVoices app: filters, select/next/prev, send bytes, favourites/recents, Storage effect, view model {#core}
- [x] `MidiShell.swift` (send, iOS pairing sheet, UserDefaults storage) {#apple-shell}
- [x] SwiftUI screens: browser, search, filters, bottom bar, devices sheet {#ui}
### Test
- [x] Rust unit tests: import (row count, no bad rows), search ranking, `Select` → exact bytes on the chosen channel, queued send on connect, next/prev wrap, persistence round-trip {#unit}
- [x] Builds: `just apple build` for the macOS and iOS simulator schemes (swiftlint isn't installed here, so it wasn't run) {#apple-build}
- [-] (iPhone on hold, the person, 4 Dec 2026: "i hpone we abandoned for now") Hardware check with the GO:KEYS on Mac and iPhone: pair, then JUNO-DS, GM2 and drum patches change the sound; confirm which channel the keyboard part listens on {#hardware} (parked with iPhone and iPad)

### Redesign
- [x] Core: `CurrentView` gains `category`, `bank`, `address`; `CategoryChip` gains `code`; tests updated {#lcd-fields}
- [x] GoKeys theme tokens and the VT323 pixel font (Space Mono removed) {#theme}
- [x] Flat components: toggle cells and groups, flat buttons, LED dot, display {#panel-kit}
- [x] BrowserScreen rebuilt: title bar, filters (category code grid), one-line list, display with − and +; custom search with ⌘F {#browser}
- [x] DevicesSheet restyled; app scene (dark scheme, hidden title bar, narrower minimum width) {#sheet-scene}
- [x] Verify: `just`, `just apple build`, snapshots at Mac and iPhone width {#verify-design}
- [x] Core: `Place` and `Open(Place)` replace tabs and filters; the view model has the tree with counts and the place title; rows name their category only when ungrouped {#tree-core}
- [x] Sidebar tree beside the list (split at ≥620 pt, turn-taking below), place header with back arrow; codes removed {#tree-ui}

### Split and layer
- [x] Hardware check: done with the app itself instead of GO:Plus (the person: "just build it, i'll test with the app") {#split-check}
- [x] `shared/src/go_keys.rs`: DT1 SysEx for part patches and zones, tested against goplus.py's own output {#split-sysex}
- [x] Shell: UMP SysEx7 packing and a sized event-list buffer; round-trip through CoreMIDI verified {#split-shell}
- [x] Core: Single/Split/Layer modes, Upper/Lower editing, split point, octave per half, send on connect, settings, view model, tests {#split-core}
- [x] UI: mode menu, Upper/Lower toggle, split point and octave menus; the display shows the other half {#split-ui}
- [x] Hardware: split, layer, back to single, reconnect (the person: "all works great") {#split-hardware}

### Edit panel (stage 1 of 3)
- [x] `part.rs`: controls described once (target, encoding, range, default, words); `go_keys::setting` tested against goplus.py {#edit-model}
- [x] Core: per-half edits, keyboard touch, ToggleEditor/SetControl/ResetControl/ResetPart, re-sent after a sound change and on connect, settings {#edit-core}
- [x] UI: Edit panel (Mix: level, pan; Play: voice, legato, glide, glide time), knobs with 40 ms throttle and reset, Touch in the Keyboards sheet {#edit-ui}
- [x] Hardware: level, pan, mono, legato, glide per half; edits kept after a new sound; touch curve and fixed velocity {#edit-hardware}
### Edit panel (stage 2 of 3): Tone, Envelope, Vibrato, Effects
- [x] Cutoff, resonance, attack, decay, release, vibrato rate/depth/delay, reverb and chorus send, velocity sensitivity {#edit-tone}
- [x] Hardware: each new knob audible on a few sounds, especially cutoff and resonance {#edit-tone-hardware}
- [x] Defaults match a GO:KEYS after power-on (glide off, reverb send 50/60/75 per part); RESET verified by reading part 1 back {#edit-defaults}
- [x] Effect sends labelled per part; a Whole keyboard section: reverb/chorus on/off and level (volume, transpose and touch removed at the person's request) {#edit-keyboard}
- [x] Hardware: reverb level and on/off audible (A/B test, 2026-11-23) {#edit-keyboard-hardware}
- [x] The upper sound is kept across launches and sent on connect {#keep-upper}
- [x] Split/layer: a display per half (lower, upper), tap to edit, replacing the Lower/Upper toggle {#two-displays}
- [x] Octave is a per-half Edit panel setting (zone +00), also with one sound; reset and kept like the others {#octave-edit}
- [x] Hardware: octave with one sound and per half {#octave-hardware}
### Review fixes (2026-11-23)
- [x] Settings loaded after a keyboard connects are sent to it {#fix-load-race}
- [x] Settings kept as JSON: missing fields default, unknown settings skipped (no more lost settings when a field is added) {#fix-settings-format}
- [x] Clavi Bass and Hammer corrected to program 39 (import tool, NOTICE); no two sounds share an address {#fix-catalogue}
- [x] Sound list sections identified by position (titles repeat) {#fix-section-ids}
- [x] A keyboard that connects in Single gets the keys too (undoes a leftover split) {#fix-single-zones}
- [x] Only GO:KEYS ports connect by themselves; other MIDI gear only from the Keyboards sheet {#fix-auto-connect}
- [x] State built only when a keyboard connects; sidebar tree counted once; search query prepared once; one `commit` for save, send and redraw {#fix-tidy}
### Seamless switching (2026-11-23)
- [x] Experiment on the GO:KEYS: swapping two parts' zones while a chord is held keeps it sounding, it releases normally, the next notes play the new sound {#seamless-experiment}
- [x] Setting in the Keyboards sheet, off by default, kept: each pick goes to the half's spare part (upper 1↔3, lower 2↔4) with its sound and every setting, then the zones swap; off goes back to parts 1 and 2 {#seamless}
- [x] Hardware: seamless switching from the app works (2026-11-23); untested with a sustain pedal (none available) {#seamless-hardware}
- [x] Findings about the keyboard (addresses, power-on values, experiments and their results) written up in `docs/go-keys-midi.md` {#findings}
### More sound shaping (2026-11-23)
- [x] Experiments: the GO:KEYS has no arpeggiator, chord memory or drum patterns (the "arpeggio" switch turns on Loop Mix mode). Loop Mix control left out at the person's request {#juno-leftovers}
- [x] Tune group: coarse, fine, bend range, temperament and key (part scale tune +25) {#tune}
- [x] Hardware: tune group audible (coarse/fine on a layer, bend range, temperaments) {#tune-hardware} (heard 31 Dec 2026: the Part tab's Coarse +12 and Bend range 12 an octave, Scale Just against Equal on C and E "wobbles less"; a layer's Coarse +12 "octave up", its Fine +50 "out of tune")
- [x] Effect types: writing the reverb type (10 00 06 00, 0–7) changes nothing audible, twice by ear; left out (fixed reverb, or the type's settings would need loading too) {#effect-types}
- [x] Own presets: a Presets place in the tree, Save (⌘S) with a suggested name, recall writes every setting (seamless on the spare parts), − / + step through them, update/rename/delete; kept in the settings {#presets}
- [x] Hardware: presets recalled on the keyboard {#presets-hardware}
- [x] The loaded preset is tracked (kept across launches): Save updates it, Save new adds one, both in the bottom bar; Edited shows when it's changed {#presets-loaded}
- [x] Investigated tone-level sound shaping (go-tone-bridge, JUNO-DS MIDI Implementation): each part's patch (`11 …`) reads and writes on the GO:KEYS, audibly (cutoff A/B, tone solos). See docs/go-keys-midi.md {#tone-editing}
- [x] Layers editor (Edit panel tab): the shell passes incoming SysEx to the core; the core reads the edited half's sound (RQ1 for the tone mix table and 4 tones), shows 4 layer cards (on/off, solo, wave, level), the wave (‹ › and a searchable picker of 1,045 names from GO Tone Bridge, stereo pairs set together), and groups: Layer, Filter, Filter/Amp envelope (shape drawn), Pitch envelope, LFO 1/2. Changes are written byte by byte, reset per setting, per layer or all; a new sound forgets them; presets and relaunches keep them {#tone-editor}
- [x] Hardware: Layers editor on the GO:KEYS (checked 2026-11-23) {#tone-editor-hardware}
- [x] Edit panel on one grid of equal cells (knobs 1, choices 1–2, envelope shapes 2, layer cards 2); groups whole, in signal order, at least as wide as their headings {#edit-grid}
- [x] Copy and paste a layer (card menu), across sounds; paste writes the whole tone and switches it on {#layer-copy}
- [x] Hardware: a pasted layer sounds like the one copied {#layer-copy-hardware} (heard 31 Dec 2026, Layer 1 pasted onto Layer 2 of 88StageGrand, each played alone: "yes")
- [x] Layer key and velocity ranges (tone mix table): shown on each card (bar and words), edited on a drawn keyboard (click or drag the nearer end; the keyboard's ends take in every key past them) and Softest/Hardest knobs; ends can't cross; reset per layer includes them {#layer-ranges}
- [x] Hardware: a layer limited to some keys or velocities plays only there {#layer-ranges-hardware} (heard 31 Dec 2026: "now it's quiet" above the keys, once the fade was off; "nothing when soft, works")
- [x] Layer fades: key and velocity fade widths (Fade below/above knobs), drawn as ramps on the key strip {#layer-fades}
- [x] Up to 4 parts on a zone map: lanes with bands (tap to edit, drag an end; each part's keys move on their own), + Part splits the edited part, Remove gives its keys to a neighbour, Start from One/Split/Layer; one LCD per part (lowest keys first, 2×2 on iPhone); spares for seamless switching are parts 5–8; settings and presets from halves read as parts {#zone-map}
- [x] Hardware: 3–4 parts, dragging a split while playing, add/remove, Layers on part 3, presets, reconnect; seamless switching on parts 5–8 {#zone-map-hardware}
- [x] ~~Dropped: the patch multi-effect. The GO:KEYS has no MFX~~ Wrong: it runs the JUNO-DS's three performance MFX. Read and heard on 2026-12-03 with `tools/probes/mfx.py`: a sound's own MFX, and a type and its parameters written by the script, MFX3 after MFX1 (see docs/go-keys-midi.md, "Multi-effects") {#mfx-experiment}
- [x] Plan the app's MFX: in docs/notes/plans/mfx.md, tracked in Blume at the time {#mfx-plan}
- [-] Parked: saving edited sounds to the keyboard's user patch slots (overwrites stored data; needs a backup and a check) {#user-patches} (parked: see ../status.md)
### Separation of concerns (2026-11-23)
- [x] Displays described by the core (`DisplayView`), one Swift display view {#soc-displays}
- [x] The keyboard's keys and split points stated once (`go_keys::KEYS`, `split_points`), and enforced {#soc-keys}
- [x] Channel menu options from the core {#soc-channels}
- [x] Settings mapping in `settings.rs`; `Scope` (part or keyboard) instead of part 0; one `go_keys::settings` {#soc-scope}
- [x] Octave words, range and encoding from `part.rs`; part controls derived from the groups {#soc-octave}
- [x] Shared Swift pieces (`FlatMenu`, `MenuChoice`, `StarButton`, `StatusLine`, compact `FlatButtonStyle`); ids from core values, not labels or positions {#soc-swift}
- [x] Unused view fields removed; `state` and the split/layer sending merged; `Filters::searching`, `Model::picked_mut`, `Model::octave` {#soc-tidy}
- [x] Dropped: accessibility and chrome wording from the core. The core works in values and codes; the shell words its own chrome {#soc-wording}
- [x] crux-midi keeps typed errors (`Option<MidiError>`), the app's core words them. Do it in one shared crux-midi: bring go-voices' copy (adds `auto_connect_only`) and the earlier app's together, publish to GitHub (ask first), and have both apps depend on it {#crux-midi-shared}
  - [x] Own repo, github.com/tszarzynski/crux-midi, tagged v0.1.0: both copies merged, `status()` a `MidiError`
  - [x] Both apps depend on it from git (tag v0.1.0); their `libs/crux-midi` copies removed
### Zone map (stage 3 of 3)
- [x] Up to 4 parts on a key-range bar, replacing Lower/Upper and the split menu {#zone-map}

### Arrangement first (2026-11-24)
- [x] Presets listed with a small zone map each. (A Sounds | Setups switch at the top was tried and dropped: presets stay in the tree) {#ui-modes}
- [x] Arrangement strip at the top: one lane per part as a dotted pad (sound, category, keys), drag an end or the middle (resize and hand cursors on the Mac), tap to select, double-tap to edit (`OpenEditor`); Add part; the preset loaded, Save, Save as {#ui-arrangement}
- [x] One display over the list, the selected part's (`ViewModel.display`), with − / + and Edit {#ui-target}
- [x] Edit panel beside the list (sheet on iPhone, half height), following the selected part; keyboard-wide effects moved to the keyboard sheet {#ui-inspector}
- [x] Buttons by what they change: the keyboard button at the end of the preset row; the preset's name as a menu (Save as, Rename; the One sound / Split / Layer starts were dropped as Add part covers them) with Save beside it; + Add part as an empty lane under the parts; Edit beside the display and − / + {#ui-placement}
- [x] GO:KEYS look: red body with rounded dark panels; lanes and buttons as dotted pads (silver = selected, wine = not); round red-rim buttons for actions (−, +, Edit, Save, Reset); amber readouts for menu values; one corner radius inside panels; one panel grey; Quicksand headings, Space Grotesk controls, JetBrains Mono readouts {#ui-gokeys}
- [x] Review fixes: menus fit their cells; ⌘S / ⌘⇧S outside the preset menu; VoiceOver keeps controls' own names; iPad sheet only closes the editor when the person closes it; shared rename alert; one count on iPhone; pads filled from a drawn tile; tooltips on controls; layer keys dragged like lanes {#ui-review}
- [x] Colours: every colour a token in `Theme.swift`; silver only for selection, key grey for keys played; changes stay red, envelopes silver, favourites amber; brighter small print; named shades instead of ad-hoc opacities; LEDs with a light rim {#ui-colours}
- [x] Spacing: one scale in `Theme.swift` (joined 3, tight 4, gap 8, page 12, section 24, row 32); every panel inset 12 {#ui-spacing}
- [x] Named Go:Voices; app icon: the round button with GO:V, drawn by `apple/scripts/icon.swift` {#icon}
- [x] About and Help: windows from the Mac's menus (⌘?), pads at the bottom of the keyboard sheet on iOS {#help}
- [x] Review fixes: keyboard sheet opens after the Edit sheet on iPhone (sheet state in the core, built only while open); a tap on a lane wobbling a little stays a tap; a layer's changed keys rimmed red; layer cards two by two at any width; a layer's band moved in one `SetLayerKeys`; one copy of the octave marks; `EditPart`/`OpenEditor` share a branch; Back to One Sound in the preset menu; iPhone portrait only {#review-2}
- [x] Text size on the Mac: View › Text Size, Comfortable (0.9× spacing, 0.93× text) or Compact (0.77×, as the iPad app on a Mac); kept between launches {#text-size}
- [x] CI: GitHub Actions builds the Mac app (universal, ad-hoc signed; no paid developer account, so not notarised) as a release for v* tags only, or by hand from the Actions tab as an artifact; README explains opening it {#ci-mac}
- [x] CI: checks and tests (`just`, `check-nostd`) on Linux for every branch push and pull request, not on tags {#ci-checks}
- [x] Release review fixes {#release-review}
  - Settings: a field of the wrong kind no longer loses the rest; nothing is saved before the settings are read, or over settings this build can't read
  - Presets never left without a name (a blank one takes the suggested name; a blank rename is ignored)
  - The core works in values: display, devices, Bluetooth, channel, seamless, tabs, the Layers status and the copied layer are values; the shell words them (`Wording.swift`), and MIDI errors come as `MidiError`
  - Unused view fields, the `futures` dependency and `Wave::is_left` removed; the envelope graph found by its controls, not its title; one patch lookup without allocating; the Sound tab's groups only built on that tab
  - Swift: one search box, sheet header and empty message; the sound list redrawn only when it changes; wave rows by wave; ⌘← ⌘→ left to the search field while typing; ⌘= for Bigger; font and CoreMIDI failures logged; Help worded per platform with every shortcut; tokens and sizes in `Theme.swift`
- [x] Idiomatic Rust pass before the first release: `commit` takes its bytes, iterator and `let … else` forms, `Patch::bank` returns an `Option` (no panic), waves found by binary search (order tested), no needless allocations, every public field documented {#rust-style}
- [x] crux-midi 0.1.1 (`toggle`/`forget` take `impl Into<String>`), tagged and pushed; go-voices on it {#crux-midi-0-1-1}
- [x] First CI run passes on GitHub's runner (macos-15; v0.1.0 released) {#ci-mac-check}
- [x] The person checks the new layout on the Mac {#ui-check}

### Lanes first (2026-11-25)
- [x] Settings in cards: the Edit panel's groups, the keyboard sheet and Help from one `Card`; a group wrapping onto more lines shares its cells out evenly (no orphan); readouts in a darker inset; one group per grid, its heading and note code gone {#cards}
- [x] View › Theme: Red (default) or Dark, the frame near-black for long sessions; kept between launches {#theme}
- [x] The LCD dropped: the selected lane is lit amber (dimmer in Dark), twice as tall, with the sound's star and an outlined EDIT; the other lanes silver, all numbered `[1]`–`[4]`; ⌘1–⌘4 select a part; − and + dropped for ↑ ↓ (also in the search field) and ⌘← ⌘→; errors as a wine banner over the list; VT323 removed; `ViewModel.display` became `current` (id and star only) {#lanes-first}
- [x] List: the current sound filled lighter instead of a dotted rim (the rim kept for the layer card and Add part); category headings and Banks as small dim capitals close to their sounds; a gentle ease to a nearby sound, a cut to just short and an ease the rest of the way for a far one {#list-polish}
- [x] Tried and kept as they were: the sampled red #D82D19 (back to #E0242B), a quieter wine, wine for the inactive lanes {#look-trials}
- [x] New README screenshot of the lanes layout {#readme-shot}

### Mute (2026-11-28)
- [x] A round button on each part's lane (Edit's outline style, filled while muted) mutes it: its level 0 on the keyboard, written after its settings so a new sound or reconnecting keeps it silent; its own level kept for unmuting; faded lane; in its menu too; not kept between launches or in presets {#mute}
- [x] Add part adds a part on every key, layered over the others, which keep their keys (it used to split the selected part) {#add-full}
- [x] Just the speaker icon, no circle, on the other parts' lanes {#mute-icon}
- [x] ⌥⌘1 to ⌥⌘4 mute or unmute a part on the Mac, without selecting it; in Help's shortcuts and the speaker's tooltip {#mute-shortcut}
- [x] A lane shows its part's octave shift after its keys (`From C4 · Oct +1`), when it has one {#lane-octave}
- [x] Hardware: mute and unmute parts of a split while playing {#mute-hardware}

### Playable sounds (2026-11-30)
- [x] Listened to first: matrix control, cutoff key follow and velocity all work on the GO:KEYS; route 1 (source 98) is what CC 1, the red modulation pad, drives; the silver pad only bends the pitch down (`docs/go-keys-midi.md`) {#playable-listen}
- [x] The sound's common settings read with its layers (block 5), kept like the other Layers edits {#common-block}
- [x] Layers: Key follow, Velocity and Res. velocity in Filter; Velocity in Amp envelope {#keyfollow} {#velocity}
- [x] Modulation group: the pad's route (source 98, else CC 1, else a free one given CC 1), 4 targets with amounts, "This layer" follows it or not; a note when every route is taken {#modulation}
- [x] Hardware: modulation, key follow and velocity from the app, Reset, and a preset {#playable-hardware}

### Editor structure (2026-11-30)
- [x] Tabs say what they change: Part (kept when you pick another sound) and Sound (reset with a new sound), with a caption line (the caption was dropped in 0.6.0; tooltips say it now) {#tabs-scope}
- [x] The Sound tab in signal-flow order, as synth editors: Wave, Pitch (with its envelope), Filter (with key follow, velocity and its envelope), Amp (level, pan, velocity, envelope), LFO 1, LFO 2, Key & velocity range; section headings for the layer and the whole sound {#signal-flow}
- [x] Whole sound: Modulation (the red pad) with a switch per layer that follows it {#whole-sound}
- [x] All layers: every playing layer edited at once, knobs by the same amount, choices alike; keys, velocities and the wave stay each layer's {#all-layers}
- [x] Names: the Part tab's Filter and Envelope offsets; Cutoff velo, Reso velo; LFO depths Pitch, Filter, Amp, Pan; Modulation targets "Vibrato (LFO 1)" … {#names}
- [x] After a first look: Filter and Amp split from their envelopes; Whole sound first; Key range (keyboard first, Low/High fade) and Velocity range (Softest, Hardest, Soft/Hard fade) as two cards {#editor-structure-2}
- [x] Modulation in its own tab (Part | Layers | Modulation): the layers following the red pad (with their waves), then what it moves; each tab's Reset only its own {#modulation-tab}
- [x] All layers hides the wave and the key and velocity ranges: each layer's own {#all-layers-ranges}
- [x] Tooltips: what each setting does to the sound, then how to change it (from the core, beside the names) {#tooltips}
- [x] Look at it on the Mac {#editor-structure-look}

### Signal-flow editor (2026-11-30)
- [x] Tabs by level: Part (kept with the part), Sound (the whole sound: character, how the layers combine, mono & glide, the red pad with the layers following), Layers; each tab's caption and Reset its own (Sound: common settings, the mix table's head, the route switches; Layers: the rest) {#tabs-by-level}
- [x] Layers: layer chips (light on/off, Solo, menu copy/paste/reset), All layers, then a diagram of how the sound flows through the layer (Wave → Pitch → Filter → Amp → out; LFO 1, LFO 2, Step LFO and Range beneath), each block summing up its part and saying what moves it or what it moves; click one to show its settings, one part at a time, no "More" folds (from the option B mockup) {#signal-flow-editor}
- [x] Edit panel pads: one size for every pad (tabs, Reset, switches, choices, Solo, Follows), as tall as a menu and at least 64 wide; icons square {#edit-pads}
- [x] Red pad as a block in the Layers diagram, beside the LFOs, with lines to what it moves; its targets and the layers following it below; the Layers tab's Reset covers it, the Sound tab keeps only character, layer combining and glide {#red-pad-block}
- [x] Layers diagram in three sections joined by arrows: a layer picker (a silver pad per layer, lit when picked: [n] and wave as the lanes, power and headphones (solo) as bare icons, changed dots dark, faded while off, no dots, its keys beneath its wave, as a lane; the arrow down fixed in the middle, border to border; the picker full width; no Whole sound label; each of the three sections in a light dotted border, every line and arrow dotted at the border's dot size, every arrow one shape; one grid: a gap the length of an arrow between every block, pad and section, layer pads over the path's blocks and All over the whole sound's column; All as a pad of the same shape; and All), an arrow down to the layer's own blocks (path and movers, no panel), and its path running on into a whole-sound column, Mix (velocity layers, structures, boosters; moved from the Sound tab) over Red pad; only the part shown lit; dotted movement lines; dark text on blocks {#layer-lanes}
- [x] Layers diagram polish: only All lit with every layer at once, and blocks say "varies" for a setting that differs between the layers that play; off layers show just Off; every column (the whole sound's too) the same width; red pad targets named short (Vibrato, not Vibrato (LFO 1)), a block's foot line up to two lines; a bar of the lit colour down the settings' edge, tying them to the lit block {#layer-polish}
- [x] Review fixes (layers editing): setting a red pad target reaches only layers the Red pad shows following, and a free route given CC 1 turns off switches left on in it; resetting a target puts back the switches it set (and a source no longer used, with them); a part of a value saved by an older build isn't sent alone, and its sound is read on connect to make it whole; a block's read request stays until the block is whole (a reply in several messages); the Sound tab's places come from its one table (`in_sound_tab`), `is_whole_sound` for what's one per sound; one rule for the layers an edit reaches (`layers::reached`), picking a layer leaves All in the core, the pads' `chosen` from it; `wave_places` and `is_own_setting` in `layer`; following the red pad written one way (`set_follows`), `ROUTE_COUNT`/`ROUTE_TARGETS`; values kept whole by one helper (`Layers::whole`); blocks' changed marks without building views; `nibbles4` shared {#review-layers}
- [x] Naming review (known synth names, Roland's meaning kept): Filter's Keys & velocity card (Velocity, Velocity curve, Reso velocity); envelopes' Atk time velo (Roland's T1 V-Sens); Amp's Pan card (Position, Key follow, Random, Alternate) and Bias card (Level, Position, Direction); Delayed start's Time; Step type (Jumps / Slopes); the red pad's Amount 1–4; stretch tuning kept 1–3; blocks' "Pan C" and "rate 98"; Part's Level & pan (not Mix, nor Output: Roland's routing) and Sound's as a choice; the keyboard's Reverb and Chorus as cards of their own, each with a Switch {#naming}
- [x] Keyboard sheet: Reverb and Chorus each a card read as an effect unit (Switch, Type, Level, then the type's own settings); settings that do nothing for the type set hidden (the reverb's feedback but for Delay and Pan delay; the chorus's depth, rate and feedback for Roland's Chorus) {#keyboard-sheet}
- [x] Decided (5 Dec 2026, the person: "i like your idea with tooltips"): labels stay a synth player's words; each tooltip ends with Roland's name from the MIDI Implementation (`shared/src/roland.rs`). Was: decide the labels' convention, pure Roland (V-Sens, Keyfollow, Portamento Mode …) or industry (Velo, Key trk, Glide …), then apply it across the editor; until then only "Atk time velo" is shortened {#naming-convention}
- [x] Second review (idiom, cleanness, separation): one queue of sound reads for the connection, each read with an id, so a late reply isn't taken by another part on the same keyboard part (a removed part's, say); Reset of "follows the red pad" puts back each switch as it was; step bars floored; `LayerControl::bytes` plain and `bytes_in(sound)` for the red pad's route; route layout by `route_source`, `ROUTE_SIZE`, `ROUTE_COUNT`, `ROUTE_TARGETS`, the place predicate `in_modulation`; `blocks()` from one LFO table, no block edited by position (the red pad's unused targets gone); short names from `layer` (`short_text`, one structures table); effect writers with arrays and Roland's type named; Swift: one MIDI message splitter, write places by address and full length, no dead `SectionHeading` or size option, one tooltip per choice {#review-idiom}
- [x] Merging queued writes keyed by the core: crux-midi 0.2.0's `SendMidi` has a `key`; the core sends a message at a time, each data set keyed by its address and length (`go_keys::messages`), and the shell replaces a waiting send with the same key, parsing no Roland messages. Local crux-midi via `[patch]` until 0.2.0 is tagged {#write-places}
- [x] Third review (idiom, leanness, boundaries): a read that loses a reply (one ahead of its turn) is asked again rather than left Reading; resetting a red pad target leaves the switches of a layer made to follow (or stop) alone; the power icon switches a layer without picking it or leaving All; the layer pad's VoiceOver action picks it; the editor's UI tables (sections, tooltips, labels, the Sound tab's groups) in `layer::ui`, a tab's Reset given its places by the app (`layers::reset_where`); `nibbles4` in `go_keys`; `layer::STEP_WAVE` beside the wave table, tested; crux-midi's one `send(device, bytes, key)`; `go_keys::Message` with a typed write place; neighbouring settings sent as one data set; no allocation to tell a tab's places or a varying wave {#review-lean}
- [x] A part's mute is kept: saved with the part (settings and presets; older files read as unmuted), restored on launch and sent as level 0 on connect {#mute-kept}
- [x] Fourth review (performance, edits, MIDI): a recalled preset writes every keyboard setting (the last one's reverb, chorus and tempo may be on the keyboard), and a connect those the app set since launch, even back at their defaults; replies matched per link (a keyboard over Bluetooth and USB answers twice); a read never answered asked again on coming back to its tab, its waiting requests dropped; settings loading after a connect have their sounds read to make parts of values whole; reads asked again sent apart from changes (no save, one render); crux-midi's SendMidi carries a list of keyed messages, one send per device; the shell's queue replaces a waiting message in its place (after a message without a key, last), without copying; tooltips and block descriptions sent once at start (`ShowTexts`), not in every render; whether changes hold part of a value known when restored, not worked out every event {#review-perf}
- [x] MIDI out of Swift: crux-midi 0.2.0's `wire` (message framing, UMP encoding and reassembly), per-link `Outbox` (keyed replacement in place) and pacing (`Connections::send`, `pace`, crux_time `NotifyAfter`, `Paced`); the core sends through `model.midi.send`, Apple on `Wire::Ump`, 10 ms gap; the Swift shell only forwards raw UMP words (`Connection::Words`), transmits what it's given (`TransmitMidi`, its destination found once on connect) and runs timers; its framing, reassembly, queue and pacing gone (455 → 272 lines) {#midi-in-core}
- [x] Reuse and structure review: a solo written again with its part's sound (reconnect, channel, seamless); a layer out of range left alone; saved layer edits out of range dropped, the checksum wrapping; one `edit` helper for every layer edit and `Layers::sound()` to read; one `codec` (encoding, value words, `Choices` from static tables) for part and layer settings; one place table per layer setting (`spec`), envelopes and whole values derived from it, `strum` for the lists; `serde_with` for lenient settings; the catalogue indexed by bank and program; whether a preset is edited worked out once a change; one range drag step for lanes and strips (Swift); files split: `view/`, `app/`, `layers/`, `layer/` modules, the tests by topic under `tests/app/` with one harness, the Swift panels into `Design/`, `Keys/`, `Arrangement/`, `Layers/`, `Browser/` {#review-structure}
- [x] Range in the Mix (Roland's Tone Mix Table): the Range block gone; the Mix's settings are the combining, then the layer picked's keys and velocities ("Layer 1 · keys"), with every layer's keys on one keyboard above; "Layers" kept, Roland's "tones" named in Help and the tooltip; "Red pad" renamed Modulation, its note explaining both pads; the list grouped by category per bank from the start; every tab's settings with the dotted edge; the caption beside the tabs (dropped in 0.6.0) {#range-in-mix}
- [x] Checked against the JUNO-DS Parameter Guide: settings that do nothing as the sound is set are dimmed, still settable (the booster without structures 3–4; a filter's settings while it's off, resonance for Low pass 2 and 3; FXM's colour and depth; an LFO's rate for Chaos, its detune for note values; the step pattern unless an LFO plays it; the bias's key and direction without a bias; a pair's first layer's pan moves with a structure of 2–10; velocity ranges unless Velocity layers is On; the sound's legato retrigger and glide settings by the part's Mono, Legato and Glide; the part's legato in Poly, glide time without a glide, the scale's key in Equal, an effect's settings while it's off); Bend range's top value is Sound's (25, Roland's PAT); a combining pair says it plays as Separate where only one layer sounds; the part's keys shade the layer lanes. Drum-kit editing left out for now {#guide-review}
- [x] Hardware: Bend range Sound's (25) bends as the sound sets, layer by layer {#bend-sound-hardware}
- [x] Two tabs, by meaning: Part is how you play the part, kept across sounds; Layers is what the sound is, reset with it. The Sound tab's six settings (analog feel, stretch tuning, legato retrigger, glide when/by/from) are the Part's, in Mono & glide and Tune: Sound's by default (nothing written, the sound plays as it's made); set, they're written after each new sound; back to Sound's (or Reset) writes the part's sound again, so its own value returns {#two-tabs}
- [x] Hardware: a set analog feel or glide type is heard after picking another sound; Sound's brings the sound's own back {#two-tabs-hardware}
- [x] The sound's other routes shown read-only in the Modulation block ("Also moving this sound": source, each target's amount and layers; dimmed when the GO:KEYS never sends the source) {#other-routes}
- [x] Test review: added the sound written again keeping layer edits and mute, Bend range's 25 written, the pair rule (now the core's), and a macOS XCTest target for the drag rules (`just apple test`); dropped tests of wording and layout only {#test-review}
- [x] Screen review cleanup: small cards side by side; knobs keep Sound's apart from their values (no pointer, double-click back); short choices as joined buttons, octave as a stepper; block summaries only what isn't neutral, the amp's envelope drawn; velocity ends dragged, not turned ("Layer 1 · fades"); ranges written on the lanes; the modulation targets as a table with the following layers as pads; only routes the GO:KEYS drives listed {#screen-cleanup}
- [x] Part: Mono and Glide as two cards {#mono-glide-split}
- [x] crux-midi 0.2.0 released (wire, outbox, pacing, TransmitMidi; tag v0.2.0), go-voices on the tag, the `[patch]` dropped {#crux-midi-0-2}
- [x] After a first look: the Edit panel takes 3/5 of the window while open; the path always one row, joined by a wire with arrows to Out; bigger blocks at a fixed height with symbols, the shown one tinted amber; dashed amber lines from each LFO to what it moves (its pan to the amp), and from the step LFO over to the LFO that plays it {#signal-flow-2}
- [x] Third look: the layers inside the source block (Layers · wave), a row each with its light, wave and S, the shown one lit, All layers at its foot (no chip row); each part's settings in cards by role (Filter: Filter, Response, Envelope, Envelope response; Amp: Level, Pan, Envelope, Envelope response, Bias, Start; Pitch: Tuning, Envelope, Envelope response; LFO: Shape, Timing, Moves; Wave: Gain, FXM; Range: Keys, Velocity), small ones in pairs, envelopes drawn across the top of their card with the stages in order beneath; the pitch envelope drawn too {#signal-flow-3}
- [x] Fourth look: no part heading over the cards (the lit block names it; its description is the block's tooltip); no card titled as a knob in it (Wave: Strength & grit; Filter: Tone; Amp: Loudness, Placement, Across the keys, Delayed start, its mode "Mode"); the layers block at a fixed width, the path's other blocks sharing the rest {#signal-flow-4}
- [x] Look at it on the Mac {#signal-flow-look}
  - [x] The README screenshot (0.6.1)

### Sound modelling (2026-11-30)
- [x] Listened to first (`docs/go-keys-midi.md`): random pitch, FXM, structure (ring, booster), the step LFO and LFO fade work; analog feel subtle; delay not confirmed {#modelling-listen}
- [x] Whole sound (Layers tab, under the cards): analog feel; structure and booster for layers 1 & 2 and 3 & 4 {#structure}
- [x] Per layer: FXM (on, colour, depth); random pitch; each LFO's fade (mode, time); the Step LFO (type, 16 steps as bars to drag, shown while an LFO's wave is Step) {#fxm} {#step-lfo}
- [x] All layers leaves the whole sound's settings alone; analog feel resets with the Layers tab, not Modulation {#whole-sound-scope}
- [x] Reset checked end to end: every kind of edit, then each tab's Reset, writes back the sound's own bytes. Values of several bytes (wave numbers, LFO rates) are kept and written whole, as the keyboard ignores part of one (Reset and presets used to send only the changed byte). A layer card's changed mark and Reset cover its own settings; whether it follows the red pad is the Modulation tab's {#reset-whole}
- [x] The rest of a tone, after listening one at a time (tone delay, pitch key follow, alternate pan, key trigger, wave gain): wave gain; pitch key follow; the full pitch envelope (levels, release, velocity, time follow); velocity curves; filter envelope velocity, attack velocity, time follow; amp attack velocity, time follow; pan follow, random and alternate pan; bias; Layer start (delay mode and time); each LFO's rate detune, delay follow, key trigger and offset. The modulation targets for the JUNO-DS's multi-effect read "Not on GO:KEYS" {#tone-rest}
- [x] Exposed since: the pitch and filter envelopes' third time and second level, legato retrigger, stretch tuning (checked against `LayerControl` and `Control`, 6 Dec 2026) {#tone-exposed}
- [-] Parked after v1: still not exposed, the TVA/TVF release velocity and wave tempo sync {#tone-unexposed} (parked: see ../status.md)
- [x] Code review fixes: a new modulation target is switched on for the layers that follow the route; following again keeps a reversed switch; following a free route gives it CC 1, and a source nothing uses any more goes back; paste keeps the layer's own route switches; whole values are padded only with known bytes; All layers sets LFO rates, delay time and random pitch alike rather than moving them; the sound tabs name the part when there are several {#review-fixes}
- [x] MIDI sent one message every 10 ms per keyboard (a burst of a few KB lost messages, checked); a reconnect sends every part, setting and layer edit again (tested) {#paced-send}
- [x] A write waiting in the queue is replaced by a newer one to the same address (it goes last), so fast drags don't lag {#send-coalesce}
- [-] Review left as is: the Layers tab waits for the sound's common block too (the GO:KEYS answers it, checked) {#common-wait} (not a to-do: left as is)
- [x] Delay, listened to: the chorus as Delay gave no echo, set as the Parameter Guide lays it out; the reverb as DELAY (type 1, its Type 6) echoes {#delay-listen}
- [x] Checked against the JUNO-DS Parameter Guide: tooltips corrected (Layer start's Normal and Hold were the wrong way round) and given its caveats (LPF2/3 ignore resonance, Bend waves need key trigger, Chaos ignores rate, rate detune not with note values, time follow skips the attack, LFO delay from release with Fade on release, a pair's pan from its second layer with structures 2–10, the booster wants gain +12, step = 50 cents at full pitch depth); rates and times past 127 named as notes (1/8T, 1/4D …); alternate pan as L/R; the modulation target TMT as "Layer switch"; SYS CTRL 1 is CC 1 on this GO:KEYS {#guide-check}
- [x] Velocity layers (TMT velocity control: Off, On, Random, Cycle) in Whole sound; the Velocity range card says when it's not On {#velocity-layers}
- [x] Whole envelopes: pitch, filter and amp with Roland's 4 times and 5 levels (Start, Attack, Peak, Decay, Break, Decay 2, Sustain, Release, End); Held note (Env mode: sustains or dies away); Mono & glide (legato retrigger, glide when, by, from) {#whole-envelopes}
- [x] Stretch tuning (common `14`: off, 1–3) in Whole sound {#stretch-tune}
- [x] Per-layer dry, chorus and reverb levels (Amp → Sends: tone `0C`–`0E`, the outputs to the MFX); a part's chorus opens only layers whose chorus isn't set there, and the tab shows them opened. Heard: Dry 0 on every layer, "distant" (4 Dec 2026). Done after: key touch, master tune and transpose (Keys card, read from the keyboard). Low priority, untestable here (no sustain pedal): pedal polarity, hold per part. From the guide, not yet: receive bend and hold per layer, the other modulation sources {#guide-next}
- [x] Hardware: Decay 2 and Break heard, Held note "dies away", Retrigger off in a legato line, Glide when Legato {#whole-envelopes-hardware}
- [x] Tempo in the keyboard sheet (`10 00 60 54`, 20–250 BPM, written and read back on the keyboard) {#tempo}
- [x] Reverb type in the keyboard sheet: the keyboard's own (SRV HALL), or REVERB's Room 1 … Hall 2, Delay, Pan delay, with its time and a delay's feedback, written together {#reverb-type}
- [x] Chorus depth, rate and feedback in the keyboard sheet (GM2 CHORUS's parameters; the keyboard's own depth is 3, barely there, so heard only when raised) {#chorus-depth}
- [x] Chorus type in the keyboard sheet: the keyboard's GM2 (Depth, Rate, Feedback), or the JUNO-DS CHORUS as heard (deep and slow, its settings fixed: its rate's 4th parameter, 2 against 100, made no clear difference) {#chorus-type}
- [x] The JUNO-DS CHORUS's own depth, rate and pre-delay: find which parameters and scales, by ear (its order may have a Hz/note switch before the rate) {#chorus-params}
  - **Parked (4 Dec 2026): not heard at all.** The Parameter Guide (p. 58) lists CHORUS as Filter, Cutoff, Pre-delay, Rate (0.05–10 Hz, note), Depth, Phase, Feedback. Five runs on part 1, chorus switch on, level 127, output MAIN: rate slow → fast in the app's layout and with a Hz/note switch before the rate (type written again after), the part's send 0 → 127 with the app's settings, then with depth 127 and feedback 100 in the switch layout, and last on JUNO Piano 1 with every MFX bypassed. The person heard no chorus in any. **Found:** the sound's layers send nothing to the chorus (JUNO Piano 1: every tone's `0D` = 0), so the part's send had nothing to scale; with the layers' sends at 127 the chorus was heard (4 Dec 2026). Its order then heard: a Hz/note switch before the rate, so depth is the 7th; the app wrote depth 0 till now (fixed, 4 Dec 2026). Depth, Rate (Hz) and Pre-delay now in the Chorus card for Juno; the part's chorus opens its sound's layers to it; types named GM2 / Juno. Heard: the rate's warble, and the buttons seen (the person: "all good"). Feedback left at 0, its scale unknown.
- [x] Second code review: the GM2 chorus's settings in Roland's GS/GM2 order (a pre-delay before the rate: Depth and Rate had been writing the rate and the pre-delay); a read's replies matched to its requests, so a late reply for a replaced sound is dropped; resetting one end of a range keeps it in order; the tempo and the effects' types sent on connect only once changed; a layer follows a route only once it has a source; settings saved with part of a value made whole once the sound is read; the settings written together in one path; the reset of every layer dropped (each tab's Reset does it); the MIDI queue's coalescing in one pass {#review-2}
- [x] Hardware: Pan delay heard; a 1/4 LFO slowing down at 60 BPM; reverb types and tempo sent again on reconnect {#effects-hardware}
- [x] Hardware: try each from the app {#modelling-hardware}

### iOS parked (2026-12-02)

iPhone and iPad are parked: the app is Mac only until there's a reason to publish on them. On both, most of the UI had problems (the editor on a phone, sheets on iPad), and every check built the core for three more targets and a second app. Their code (the `#if os(iOS)` branches, `Pairing.swift`, the compact layouts) stays in place but isn't built, so it will drift.

To bring them back:
- restore the GoVoices-iOS target in `apple/project.yml` (as it was at 13197cf);
- remove `ios_architectures` and `simulator_architectures` from `shared_ffi/boltffi.toml`;
- add the iOS targets back to `just apple install-targets` and the simulator build to `just apple build`;
- add an iOS build to CI.

Then expect a catch-up: fix whatever stopped compiling, and redo the layouts. iPhone as a performance remote (sounds, presets, parts, effects; no editor), and on a wide iPad the editor inline as on the Mac rather than in a sheet.

### Presets, Compare and Changed (0.5.0–0.6.1, 2026-12-02)
- [x] New (⌘N, first in the preset's menu) starts again from one part on every key playing 88StageGrand, with the keyboard's own settings; New with This Sound, in a sound's menu, starts one with that sound {#new-preset}
- [x] Revert to Saved, in the preset's menu while it's changed; before a new or another preset replaces unsaved changes (stepping with the arrows too), the app asks whether to save them {#revert-ask}
- [x] Compare, beside Reset: hold it to hear the part's sound as it was made, without its settings or layer edits {#compare}
- [x] Changed, a tab of its own (Part · Layers · Changed): every changed setting, named in full (Layer 2 · Filter · Cutoff, Mix · Combining 1 & 2), with its value and a button to put it back {#changed-tab}
- [x] Reset named per tab: Reset Part, Reset All Layers, Reset All {#reset-labels}
- [x] A block of the Layers diagram resets from its menu (right-click, Reset <block>) {#block-reset}
- [x] Reverb and chorus as pads in the top bar, beside the keyboard button: silver with their type while on, wine-red while off; a click turns one on or off {#effect-pads}
- [x] Copy Settings to, in a lane's menu: another part gets this one's Part-tab settings, not its sound, layers or keys {#copy-settings}
- [x] Connect keyboard where the Layers tab has no sound to show, opening the keyboards sheet {#connect-prompt}
- [x] `just apple run`: build the Mac app and open it without Xcode {#apple-run}
- [x] CI: checks on branch pushes and pull requests only, the Mac app on v* tags only {#ci-split}
- [x] The line beside the editor tabs dropped (the Reset labels need the room), and the editor's scope line gone from the core {#caption-dropped}
- [x] Layer pads without their keys text {#layer-pad-keys}
- [x] The window kept wide enough for the tree, the list and the Edit panel {#min-width}

### Effects (0.7.0, 2026-12-04)
- [x] The keyboard's multi-effects: an Effects window of how each part's sound flows, 47 of the JUNO-DS's effect types with their settings, each effect's own sends, all heard on a GO:KEYS; the whole plan and its findings are in [mfx.md](mfx.md) {#effects}
- [x] Velocity curves drawn in their menu, with names (Linear … Reverse S) {#velocity-curves}
- [x] README: the main window again and the Effects window {#readme-0-7}

### Controls (0.8.0, 2026-12-04)
- [x] Effect controls: a Controls card per effect, up to four controls, each the red pad, bend (both pads) or the pedal moving one of the settings its type lets a control move; heard on a GO:KEYS. The plan and findings: [controls.md](controls.md) {#effect-controls}
- [x] The sound's other modulation routes editable in Layers, Modulation: source, four targets and amounts, each layer Off, On or Reverse; add and remove; heard on a GO:KEYS {#editable-routes}

### From the JUNO-DS documents (5 December 2026)
- [x] Read the MIDI Implementation's address map and the Parameter Guide against the app; findings in `docs/go-keys-midi.md` ("Checked against the JUNO-DS documents"); probes in `tools/probes/system.py` {#juno-docs}
- [x] Part solo: headphones on each lane (with more than one part), one part at a time, the others faded; Performance Common `0C`, following a part to its spare; not kept. Heard {#part-solo}
- [x] Reverb and chorus "Sound's": the first part's sound's own (Performance Common `33`/`34`), following it to its spare; their Level dimmed (the sound's own level is used). Heard {#shared-sound-s}
- [x] "Layer switch" works: the sound's TMT Control Switch (`28`) on while a route moves it, back as the sound had it otherwise. Heard with the probe {#tmt-control}
- [x] Temperaments: the System's Scale Tune Switch read on; nothing to do {#scale-tune-switch}
- [x] Patch Remain: held notes outlive a sound change (heard), also picked from the app with the part's settings and layer edits written after the sound (heard: kept; only the effect changes under them, as it did with seamless switching) {#patch-remain}
- [x] Seamless switching removed (the person: "remove seamless"): no spare parts 5–8, zone swaps or parking, no setting; every pick goes to the part's own keyboard part, and each connect switches Patch Remain on (System Common `07`). Old settings with it on just play normally; parts 5–8 are still switched off on connect, as an earlier version may have left them on {#seamless-removed}
- [x] The person tries Chain again: both known issues resolved (an effect no part picks now passes through; the silent part doesn't happen with real parts), see `chain.md` {#chain-after-seamless}
- Not now (the person, 5 Dec 2026): different bend up and down ("sounds niche"). Master tune: already in the Keys card.

### 0.9.0 (2026-12-05)
- [x] Released: effects Split or Chain, the Juno chorus's own settings, per-layer dry/chorus/reverb sends, the Keys card (velocity, curve, master tune, transpose), part solo, Patch Remain in place of seamless switching, the JUNO-DS document fixes. Without the classic-sound presets, which carry on on the `presets` branch (the person: "keep presets work on a separate branch") {#release-0-9}
- [x] v1.0: drum kits and the Drum Kit Editor, the Layers Editor (no Layers tab on the Mac), tags, search by wave and More Like This, the code review's fixes; notes in `docs/releases/v1.0.0.md`, which the release workflow uses. Without the `presets` branch's newer drafts (the person, 6 Dec 2026: "leave presets out"). Parked after it: the effects mute, saving kits and sounds to the keyboard's user slots, a drum-kit preset marked on its lane, release velocity and wave tempo sync {#release-1-0}

### Review
- [x] The person tries the app with the GO:KEYS {#review}

## Verification
- Done once, when crux-midi was extracted (historical): the earlier app on the branch: `just`, `just check-nostd`, `just apple build`, `just android build`, `just flutter-test`, `just cardputer build` and `just cardputer clippy` are all green, and the wire fixtures are unchanged apart from `SendMidi`.
- go-voices: `cargo nextest run`, `cargo clippy` (pedantic and nursery, as in the earlier app), `just apple build`.
- Manual: run on the Mac, connect "GO:KEYS MIDI", search "pad", click results and check that the sound changes. Use ↑ and ↓ (or ⌘← and ⌘→) to step through. Relaunch and check that it reconnects and that favourites and recents persist. (iPhone and iPad: see "iOS parked".)
